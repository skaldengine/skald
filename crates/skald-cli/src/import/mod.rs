//! `skald import`: Modelle aus anderen Programmen werden zu Modell, Textursätzen und Materialien im Ordner eines Spiels.
//! glTF schaut nach +z und zählt grüne Normalen nach oben, Skald nach −z und nach unten. Beides dreht sich hier um.
mod beast;
mod clear;
mod convert;
mod corners;
mod curve;
mod fields;
mod folder;
mod human;
mod lamps;
mod limbs;
mod looks;
mod lost;
mod material;
mod merge;
mod morphs;
mod motion;
mod ours;
mod owner;
mod part;
mod pose;
mod prefab;
mod record;
mod refs;
mod roles;
mod scene;
mod shade;
mod single;
mod size;
mod skeleton;
mod solid;
mod source;
mod split;
mod store;
mod swing;
mod tangents;
#[cfg(test)]
mod tests;
mod textures;
mod tones;
mod vrm;
mod watch;

use crate::names::{name_ok, slug};
use anyhow::{Context, Result, anyhow, ensure};
use skald_core::files::Workspace;
use skald_read::gltf::Doc;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{File, OpenOptions, TryLockError},
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
};

/// Steht für die Datei, wenn niemand eine nennt
const ALL: &str = "*";

#[derive(clap::Args, Clone)]
pub struct Opts {
    /// File: .glb, .gltf, .vrm, .fbx, .usdz, .usd or .obj, a scene of Godot or Unity as .tscn, .unity or .prefab, a motion as .bvh or .vrma, a recipe for
    /// motions as .toml, a folder with any models or motions, or the name of an earlier import to repeat it.
    /// With --watch it may be left out, then everything is watched that was ever imported
    #[arg(default_value = ALL, hide_default_value = true)]
    file: PathBuf,
    /// Stay and import again whenever the file is saved. The running game shows it at once
    #[arg(long)]
    watch: bool,
    /// Name in the game, default is the file name. For a folder it goes in front of the name of each file
    #[arg(long)]
    name: Option<String>,
    /// Scale factor, for example 0.01 if the file was made in centimetres. Without it the size of a human and of an OBJ
    /// file is put right if it cannot be true
    #[arg(long)]
    scale: Option<f32>,
    /// Axis that points up in the file, if it is not y or the file lies on its side: y or z
    #[arg(long, value_parser = ["y", "z"])]
    up: Option<String>,
    /// Turn around the vertical axis, in degrees. Default 180: forward is +z in glTF and FBX, and −z in Skald
    #[arg(long, allow_hyphen_values = true)]
    turn: Option<f32>,
    /// Bring the whole file as a scene: every thing at its place, equal ones in one [[place]], with lamps, sun,
    /// cameras and everything that moves. NAME is the scene in the game, a new one or one that is there
    #[arg(long, value_name = "NAME", conflicts_with_all = ["split", "motions"])]
    scene: Option<String>,
    /// Which scene of the file, by name, if it has several. Default is the one the file opens with
    #[arg(long, value_name = "NAME")]
    file_scene: Option<String>,
    /// Leave out the skeleton, the model keeps the pose from the file
    #[arg(long = "static")]
    rigid: bool,
    /// Vertex colours are already Skald masks (occlusion, snow, variation, second layer), not a colour
    #[arg(long)]
    masks: bool,
    /// One model per object in the file, each standing at its own origin. For sets of rocks or plants
    #[arg(long)]
    split: bool,
    /// Cut-out parts such as leaves do not sway in the wind
    #[arg(long)]
    calm: bool,
    /// Import only the animations of the file, not its model. Always so for .bvh and .vrma
    #[arg(long)]
    motions: bool,
    /// Import only the model, not its animations
    #[arg(long, conflicts_with = "motions")]
    no_motions: bool,
    /// Motions: library to add to, `motions/<library>.skmo`. Default is the name
    #[arg(long)]
    library: Option<String>,
    /// TOML file that assigns bones, for names that are not recognised: hips = "MyPelvis". For models and motions
    #[arg(long)]
    bones: Option<PathBuf>,
    /// Motions: only this part, in seconds: 1.5,4
    #[arg(long, value_parser = range)]
    range: Option<[f32; 2]>,
    /// Motions: find a part that repeats without a seam
    #[arg(long = "loop")]
    round: bool,
    /// Replace what is in the game under the same name, even if it came from another file
    #[arg(long)]
    replace: bool,
    /// Motions: origin and licence, is written into the library
    #[arg(long)]
    credit: Option<String>,
}
impl Opts {
    /// Knochen von Hand: Skald-Name → Name in der Datei
    fn own_bones(&self) -> Result<BTreeMap<String, String>> {
        let Some(f) = &self.bones else { return Ok(BTreeMap::new()) };
        let what = || f.display().to_string();
        toml::from_str(&std::fs::read_to_string(f).with_context(what)?).with_context(what)
    }
}
pub fn range(s: &str) -> Result<[f32; 2], String> {
    let v: Vec<f32> = s.split([',', ';']).filter_map(|x| x.trim().parse().ok()).collect();
    <[f32; 2]>::try_from(v).map_err(|_| "two numbers expected, for example 1.5,4".into())
}
/// Die Datei mit der Szene, die gewünscht ist
fn open(o: &Opts) -> Result<Doc> {
    let mut doc = skald_read::open(&o.file)?;
    if let Some(s) = &o.file_scene {
        doc.choose(s)?;
    }
    Ok(doc)
}
/// Ein Auftrag: welche Datei, unter welchem Namen, in welches Spiel
struct Job<'a> {
    /// Ordner des Spiels
    dir: PathBuf,
    name: String,
    doc: Doc,
    o: &'a Opts,
    /// Der Auftrag, zu dem dieser gehört, etwa die Szene einer Figur. Unter dessen Namen steht er in `imports.toml`
    of: Option<&'a Job<'a>>,
    owners: owner::Owners,
}
impl Job<'_> {
    fn whole(&self) -> &Job<'_> {
        self.of.unwrap_or(self)
    }
}

pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<()> {
    let dir = root.game(game);
    ensure!(dir.join("game.toml").exists(), "Game '{game}' does not exist. Create it with: skald new {game}");
    ensure!(o.scale.is_none_or(|s| s > 0.0 && s.is_finite()), "--scale must be greater than 0");
    ensure!(o.scene.as_deref().is_none_or(name_ok), "--scene can only have a–z, digits, _ and -");
    if o.watch {
        return watch::run(root, &dir, o);
    }
    ensure!(o.file.as_os_str() != ALL, "Which file? For example: skald import chair.glb");
    order(root, &dir, o, None)
}
/// Eine Datei, ein Ordner oder der Name eines früheren Imports. `only`: aus dem Ordner nur diese
fn order(root: &Workspace, dir: &Path, o: &Opts, only: Option<&BTreeSet<PathBuf>>) -> Result<()> {
    let _turn = turn(root)?;
    if let Some(o) = record::again(dir, o)? {
        return one(root, dir, o.name.as_deref().unwrap_or_default(), &o, None);
    }
    if o.file.is_dir() {
        ensure!(o.name.as_deref().is_none_or(name_ok), "--name can only have a–z, digits, _ and -");
        return folder::run(root, dir, o, only);
    }
    let name = o.name.clone().unwrap_or_else(|| slug(&o.file.file_stem().unwrap_or_default().to_string_lossy()));
    ensure!(name_ok(&name), "'{name}' cannot be used as a name. Choose one with --name (a–z, digits, _ and -)");
    one(root, dir, &name, o, None)
}
/// Zwei Importe zugleich, etwa aus Blender und aus dem Editor, verlören Einträge in `materials.toml`. Der zweite wartet
fn turn(root: &Workspace) -> Result<File> {
    let at = root.join("cache");
    std::fs::create_dir_all(&at)?;
    let p = at.join("import.lock");
    let f = OpenOptions::new().create(true).truncate(false).write(true).open(&p);
    let f = f.with_context(|| p.display().to_string())?;
    if let Err(TryLockError::WouldBlock) = f.try_lock() {
        println!("Waiting for another import to end …");
        f.lock()?;
    }
    // Manche Netzlaufwerke können das nicht, dann geht es ohne
    Ok(f)
}
/// Auch ein Absturz beim Lesen gilt nur für diese Datei
fn safe(f: impl FnOnce() -> Result<()>) -> Result<()> {
    let broken = |_| Err(anyhow!("reading it broke off, the file is probably damaged"));
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(broken)
}
/// Eine Datei. `pack`: Bibliothek für Bewegungen, wenn niemand eine andere nennt
fn one(root: &Workspace, dir: &Path, name: &str, o: &Opts, pack: Option<&str>) -> Result<()> {
    let into = || Opts { library: o.library.clone().or(pack.map(String::from)), ..o.clone() };
    if motion::is_motion(o) {
        return motion::run(root, dir, name, &into());
    }
    let doc = open(o)?;
    let moves = o.scene.is_none() && !doc.list("animations").is_empty();
    if moves && doc.nodes().iter().all(|n| n.mesh.is_none()) {
        motion::tell(&doc);
        return motion::bring(dir, name, &into(), Some(&doc));
    }
    merge::check(dir)?;
    let owners = owner::Owners::read(dir, name, o)?;
    let j = Job { dir: dir.into(), name: name.into(), doc, o, of: None, owners };
    let done = match &o.scene {
        Some(scene) => scene::run(&j, scene),
        None if o.split => split::run(&j),
        // Lieber jetzt als nach den Bildern
        None => j.owners.check(name, o).and_then(|_| single::run(&j)),
    };
    done.and(j.owners.note(dir, name))
}

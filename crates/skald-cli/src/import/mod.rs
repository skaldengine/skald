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

pub use record::came_from;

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

const ALL: &str = "*";

#[derive(clap::Args, Clone)]
pub struct Opts {
    #[arg(default_value = ALL, hide_default_value = true, help = "File: .glb, .gltf, .vrm, .fbx, .usdz, .usd or .obj, a scene of Godot or Unity as .tscn, .unity or .prefab, a motion as .bvh or .vrma, a recipe for motions as .toml, a folder with any models or motions, or the name of an earlier import to repeat it. With --watch it may be left out, then everything is watched that was ever imported")]
    file: PathBuf,
    #[arg(long, help = "Stay and import again whenever the file is saved. The running game shows it at once")]
    watch: bool,
    #[arg(
        long,
        help = "Name in the game, default is the file name. For a folder it goes in front of the name of each file"
    )]
    name: Option<String>,
    #[arg(
        long,
        help = "Scale factor, for example 0.01 if the file was made in centimetres. Without it the size of a human and of an OBJ file is put right if it cannot be true"
    )]
    scale: Option<f32>,
    #[arg(long, value_parser = ["y", "z"], help = "Axis that points up in the file, if it is not y or the file lies on its side: y or z")]
    up: Option<String>,
    #[arg(
        long,
        allow_hyphen_values = true,
        help = "Turn around the vertical axis, in degrees. Default 180: forward is +z in glTF and FBX, and −z in Skald"
    )]
    turn: Option<f32>,
    #[arg(long, value_name = "NAME", conflicts_with_all = ["split", "motions"], help = "Bring the whole file as a scene: every thing at its place, equal ones in one [[place]], with lamps, sun, cameras and everything that moves. NAME is the scene in the game, a new one or one that is there")]
    scene: Option<String>,
    #[arg(
        long,
        value_name = "NAME",
        help = "Which scene of the file, by name, if it has several. Default is the one the file opens with"
    )]
    file_scene: Option<String>,
    #[arg(long = "static", help = "Leave out the skeleton, the model keeps the pose from the file")]
    rigid: bool,
    #[arg(
        long,
        help = "Vertex colours are already Skald masks (occlusion, snow, variation, second layer), not a colour"
    )]
    masks: bool,
    #[arg(
        long,
        help = "One model per object in the file, each standing at its own origin. For sets of rocks or plants"
    )]
    split: bool,
    #[arg(long, help = "Cut-out parts such as leaves do not sway in the wind")]
    calm: bool,
    #[arg(long, help = "Import only the animations of the file, not its model. Always so for .bvh and .vrma")]
    motions: bool,
    #[arg(long, conflicts_with = "motions", help = "Import only the model, not its animations")]
    no_motions: bool,
    #[arg(long, help = "Motions: library to add to, `motions/<library>.skmo`. Default is the name")]
    library: Option<String>,
    #[arg(
        long,
        help = "TOML file that assigns bones, for names that are not recognised: hips = \"MyPelvis\". For models and motions"
    )]
    bones: Option<PathBuf>,
    #[arg(
        long,
        conflicts_with_all = ["human", "bones", "rigid"],
        help = "The skeleton is an animal, even if its bones are called like those of a human"
    )]
    beast: bool,
    #[arg(long, conflicts_with = "rigid", help = "The skeleton is a human, even if it stands on four feet")]
    human: bool,
    #[arg(long, value_parser = range, help = "Motions: only this part, in seconds: 1.5,4")]
    range: Option<[f32; 2]>,
    #[arg(long = "loop", help = "Motions: find a part that repeats without a seam")]
    round: bool,
    #[arg(long, help = "Replace what is in the game under the same name, even if it came from another file")]
    replace: bool,
    #[arg(long, help = "Motions: origin and licence, is written into the library")]
    credit: Option<String>,
}
impl Opts {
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
fn open(o: &Opts) -> Result<Doc> {
    let mut doc = skald_read::open(&o.file)?;
    if let Some(s) = &o.file_scene {
        doc.choose(s)?;
    }
    Ok(doc)
}
struct Job<'a> {
    dir: PathBuf,
    name: String,
    doc: Doc,
    o: &'a Opts,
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
    Ok(f)
}
fn safe(f: impl FnOnce() -> Result<()>) -> Result<()> {
    let broken = |_| Err(anyhow!("reading it broke off, the file is probably damaged"));
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(broken)
}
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
        None => j.owners.check(name, o).and_then(|_| single::run(&j)),
    };
    done.and(j.owners.note(dir, name))
}

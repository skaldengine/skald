//! Ein ganzer Ordner auf einmal: jede Datei darin unter ihrem eigenen Namen. Eine kaputte hält die anderen nicht auf,
//! und am Ende steht, was mitkam und was nicht.
use super::{Opts, one};
use crate::names::slug;
use anyhow::{Result, ensure};
use skald_core::files::Workspace;
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    path::{Path, PathBuf},
};

/// Tiefer sucht niemand seine Modelle
const DEEP: usize = 16;
/// Dateien mit Modellen darin, die nur ihr eigenes Programm lesen kann. Nur sie werden als ausgelassen genannt
const FOREIGN: [&str; 20] = [
    "blend",
    "max",
    "ma",
    "mb",
    "c4d",
    "usd",
    "usda",
    "usdc",
    "usdz",
    "dae",
    "3ds",
    "stl",
    "ply",
    "abc",
    "uasset",
    "umap",
    "prefab",
    "unitypackage",
    "ztl",
    "x3d",
];

#[derive(Default)]
struct Found {
    /// Weg im Ordner und Name im Spiel
    files: Vec<(PathBuf, String)>,
    /// Dasselbe noch einmal in einem anderen Format
    twins: Vec<PathBuf>,
    /// Endung → Anzahl
    foreign: BTreeMap<String, usize>,
}
fn end(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}
/// Alle Dateien unter `dir`, Wege von dort aus. Verstecktes und Verknüpfungen bleiben draußen
fn walk(dir: &Path, sub: &Path, deep: usize, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir.join(sub)).into_iter().flatten().flatten() {
        let (at, hidden) = (sub.join(e.file_name()), e.file_name().to_string_lossy().starts_with('.'));
        match e.file_type() {
            Ok(t) if t.is_dir() && !hidden && deep < DEEP => walk(dir, &at, deep + 1, out),
            Ok(t) if t.is_file() && !hidden => out.push(at),
            _ => {}
        }
    }
}
/// Was davon gelesen wird und wie es heißt. `front`: davor in jedem Namen
fn sort(mut all: Vec<PathBuf>, front: Option<&str>) -> Found {
    // Dasselbe Ding im besten Format zuerst
    let rank = |p: &Path| skald_read::MODELS.iter().position(|e| *e == end(p));
    all.sort_by_key(|p| (p.with_extension("").to_string_lossy().to_lowercase(), rank(p), p.clone()));
    let (mut f, mut things, mut taken) = (Found::default(), HashSet::new(), BTreeSet::new());
    for p in all {
        let e = end(&p);
        let motion = skald_read::MOTIONS.contains(&e.as_str());
        if rank(&p).is_none() && !motion {
            if FOREIGN.contains(&e.as_str()) {
                *f.foreign.entry(e).or_default() += 1;
            }
            continue;
        }
        if !motion && !things.insert(p.with_extension("").to_string_lossy().to_lowercase()) {
            f.twins.push(p);
            continue;
        }
        let part = |s: Option<&std::ffi::OsStr>| slug(&s.unwrap_or_default().to_string_lossy());
        let (own, above) = (part(p.file_stem()), part(p.parent().and_then(Path::file_name)));
        let own = if own.is_empty() { "model".into() } else { own };
        let with = |parts: &[&str]| parts.iter().filter(|p| !p.is_empty()).copied().collect::<Vec<_>>().join("_");
        let front = front.unwrap_or_default();
        // Gibt es den Namen schon, hilft der Ordner, und wenn der nicht reicht, eine Nummer
        let numbered = (2..).map(|k: usize| with(&[front, &above, &own, &k.to_string()]));
        let mut names = [with(&[front, &own]), with(&[front, &above, &own])].into_iter().chain(numbered);
        if let Some(n) = names.find(|n| taken.insert(n.clone())) {
            f.files.push((p, n));
        }
    }
    f
}

pub fn run(root: &Workspace, dir: &Path, o: &Opts) -> Result<()> {
    let mut all = vec![];
    walk(&o.file, Path::new(""), 0, &mut all);
    // Nur Bewegungen: --name nennt die Bibliothek und steht nicht vor jeder einzelnen
    let f = sort(all, o.name.as_deref().filter(|_| !o.motions));
    let foreign = f.foreign.iter().map(|(e, n)| format!("{n} × .{e}")).collect::<Vec<_>>().join(", ");
    ensure!(
        !f.files.is_empty(),
        "{} has no models in it. Skald reads {}, .bvh and .vrma{}",
        o.file.display(),
        skald_read::endings(),
        if foreign.is_empty() { String::new() } else { format!(", but not {foreign}. Export those as .glb") }
    );
    // Lauter einzelne Bewegungen gehören zusammen
    let whole = std::path::absolute(&o.file)?;
    let pack = Some(slug(&whole.file_name().unwrap_or_default().to_string_lossy())).filter(|p| !p.is_empty());
    let pack = o.name.clone().filter(|_| o.motions).or(pack).unwrap_or("motions".into());
    let mut failed = vec![];
    for (i, (file, name)) in f.files.iter().enumerate() {
        let shown = file.to_string_lossy().replace('\\', "/");
        println!("[{}/{}] {shown}", i + 1, f.files.len());
        let own = Opts { file: o.file.join(file), name: Some(name.clone()), ..o.clone() };
        if let Err(e) = one(root, dir, name, &own, Some(&pack)) {
            println!("  Failed: {e:#}");
            failed.push(shown);
        }
    }
    println!("\nImported {} of {} files from {}", f.files.len() - failed.len(), f.files.len(), o.file.display());
    for t in &f.twins {
        println!("  Skipped {}: the same thing is there in a better format", t.display());
    }
    if !foreign.is_empty() {
        println!("  Not read: {foreign}. Only their own programs can open them, export .glb there");
    }
    // Zwischen Bewegungen liegt oft eine Figur ohne welche, das ist kein Fehler
    let fine = failed.is_empty() || o.motions && failed.len() < f.files.len();
    ensure!(fine, "{} files could not be imported: {}", failed.len(), failed.join(", "));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn named(files: &[&str], front: Option<&str>) -> Found {
        sort(files.iter().map(PathBuf::from).collect(), front)
    }
    #[test]
    fn every_file_gets_a_name_of_its_own() {
        let f = named(&["b/Chair.fbx", "a/Chair.fbx", "a/Table 1.glb", "walk.bvh", "run.vrma", "wood.png"], None);
        let names: Vec<&str> = f.files.iter().map(|f| f.1.as_str()).collect();
        assert_eq!(names, ["chair", "table_1", "b_chair", "run", "walk"]);
        assert!(f.foreign.is_empty() && f.twins.is_empty());
        assert_eq!(named(&["a/x.obj"], Some("pack")).files[0].1, "pack_x");
    }
    #[test]
    fn the_best_format_wins() {
        let f = named(&["x.obj", "x.FBX", "x.glb", "y.obj", "x.blend", "z.blend"], None);
        let files: Vec<_> = f.files.iter().map(|f| f.0.to_string_lossy().into_owned()).collect();
        assert_eq!((files, f.twins.len()), (vec!["x.glb".to_string(), "y.obj".into()], 2));
        assert_eq!(f.foreign, BTreeMap::from([("blend".to_string(), 2)]));
    }
}

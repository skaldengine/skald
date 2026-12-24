//! Ein ganzer Ordner auf einmal: jede Datei darin unter ihrem eigenen Namen. Eine kaputte hält die anderen nicht auf,
//! und am Ende steht, was mitkam und was nicht.
use super::{Opts, one, record, safe};
use crate::names::{name_ok, slug};
use anyhow::{Result, ensure};
use skald_core::files::Workspace;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    path::{Path, PathBuf},
};

/// Tiefer sucht niemand seine Modelle
const DEEP: usize = 16;
/// Dateien mit Modellen darin, die nur ihr eigenes Programm lesen kann. Nur sie werden als ausgelassen genannt
const FOREIGN: [&str; 19] = [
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
    /// Szenen anderer Engines. Sie enthalten die Modelle neben ihnen, und jede will ihren eigenen Namen
    scenes: Vec<PathBuf>,
    /// Endung → Anzahl
    foreign: BTreeMap<String, usize>,
}
fn end(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}
/// Alle Dateien unter `dir`, Wege von dort aus. Verstecktes und Verknüpfungen bleiben draußen
pub fn walk(dir: &Path, sub: &Path, deep: usize, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir.join(sub)).into_iter().flatten().flatten() {
        let (at, hidden) = (sub.join(e.file_name()), e.file_name().to_string_lossy().starts_with('.'));
        match e.file_type() {
            Ok(t) if t.is_dir() && !hidden && deep < DEEP => walk(dir, &at, deep + 1, out),
            Ok(t) if t.is_file() && !hidden => out.push(at),
            _ => {}
        }
    }
}
/// Wie die Dateien beim letzten Mal hießen: Weg im Ordner → Name. Was sich nicht unterscheiden lässt, fehlt. Dazu die
/// Namen von Dingen aus anderen Ordnern, damit keine Datei hier sie nimmt. Bei ihnen steht der ganze Weg
fn before(dir: &Path, folder: &Path, all: &[PathBuf]) -> Result<HashMap<PathBuf, String>> {
    let old = record::load(dir)?;
    let mut by: HashMap<String, Vec<&PathBuf>> = HashMap::new();
    all.iter().for_each(|p| by.entry(record::way(dir, &folder.join(p))).or_default().push(p));
    let mut names: HashMap<&str, Vec<&String>> = HashMap::new();
    old.iter().for_each(|(n, r)| names.entry(r.file.as_str()).or_default().push(n));
    let mut out = HashMap::new();
    for (way, files) in &by {
        let own = names.get(way.as_str()).map_or(&[][..], |n| n);
        if let ([p], [n]) = (&files[..], own) {
            out.insert(p.to_path_buf(), n.to_string());
        }
    }
    // Gibt es die Datei nicht mehr, ist sie wohl umgezogen und liegt jetzt hier
    for (n, r) in old.iter().filter(|(_, r)| !by.contains_key(&r.file) && dir.join(&r.file).exists()) {
        for n in r.models.iter().chain([n]) {
            out.insert(dir.join(&r.file).join(n), n.clone());
        }
    }
    Ok(out)
}
/// Was davon gelesen wird und wie es heißt. `front`: davor in jedem Namen, `old`: Namen vom letzten Mal
fn sort(mut all: Vec<PathBuf>, front: Option<&str>, old: &HashMap<PathBuf, String>) -> Found {
    // Dasselbe Ding im besten Format zuerst
    let rank = |p: &Path| skald_read::MODELS.iter().position(|e| *e == end(p));
    // Weiter oben liegt, was den kurzen Namen verdient
    let deep = |p: &Path| p.components().count();
    all.sort_by_key(|p| (deep(p), p.with_extension("").to_string_lossy().to_lowercase(), rank(p), p.clone()));
    let (mut f, mut things) = (Found::default(), HashSet::new());
    // Ein Name vom letzten Mal steht vielleicht schon in Szenen, eine neue Datei darf ihn nicht nehmen
    let mut taken: BTreeSet<String> = old.values().cloned().collect();
    for p in all {
        let e = end(&p);
        let motion = skald_read::MOTIONS.contains(&e.as_str());
        if rank(&p).is_none() && !motion {
            if skald_read::SCENES.contains(&e.as_str()) {
                f.scenes.push(p);
            } else if FOREIGN.contains(&e.as_str()) {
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
        // `con.glb` hieße wie ein Gerät von Windows
        let own = match own {
            o if o.is_empty() => "model".into(),
            o if !name_ok(&o) => format!("model_{o}"),
            o => o,
        };
        let with = |parts: &[&str]| parts.iter().filter(|p| !p.is_empty()).copied().collect::<Vec<_>>().join("_");
        let front = front.unwrap_or_default();
        // Gibt es den Namen schon, hilft der Ordner, und wenn der nicht reicht, eine Nummer
        let numbered = (2..).map(|k: usize| with(&[front, &above, &own, &k.to_string()]));
        let short = [with(&[front, &own]), with(&[front, &above, &own])];
        let count = |n: &str| n.strip_prefix(&format!("{}_", short[1])).is_some_and(|k| k.parse::<usize>().is_ok());
        if let Some(n) = old.get(&p).filter(|n| short.contains(n) || count(n)) {
            f.files.push((p, n.clone()));
            continue;
        }
        let mut names = short.into_iter().chain(numbered);
        if let Some(n) = names.find(|n| taken.insert(n.clone())) {
            f.files.push((p, n));
        }
    }
    f
}

/// `only`: nur diese Dateien, Wege im Ordner. Wie sie heißen, hängt trotzdem an allen
pub fn run(root: &Workspace, dir: &Path, o: &Opts, only: Option<&BTreeSet<PathBuf>>) -> Result<()> {
    let mut all = vec![];
    walk(&o.file, Path::new(""), 0, &mut all);
    // Nur Bewegungen: --name nennt die Bibliothek und steht nicht vor jeder einzelnen
    let old = before(dir, &o.file, &all)?;
    let mut f = sort(all, o.name.as_deref().filter(|_| !o.motions), &old);
    let foreign = f.foreign.iter().map(|(e, n)| format!("{n} × .{e}")).collect::<Vec<_>>().join(", ");
    ensure!(
        !f.files.is_empty(),
        "{} has no models in it. Skald reads {}, .bvh and .vrma{}",
        o.file.display(),
        skald_read::endings(),
        if foreign.is_empty() { String::new() } else { format!(", but not {foreign}. Export those as .glb") }
    );
    if let Some(only) = only {
        f.files.retain(|(p, _)| only.contains(p));
        (f.twins, f.scenes) = (vec![], vec![]);
        if f.files.is_empty() {
            return Ok(());
        }
    }
    // Lauter einzelne Bewegungen gehören zusammen
    let whole = std::path::absolute(&o.file)?;
    let pack = Some(slug(&whole.file_name().unwrap_or_default().to_string_lossy())).filter(|p| !p.is_empty());
    let pack = o.name.clone().filter(|_| o.motions).or(pack).unwrap_or("motions".into());
    let mut failed = vec![];
    for (i, (file, name)) in f.files.iter().enumerate() {
        let shown = file.to_string_lossy().replace('\\', "/");
        println!("[{}/{}] {shown}", i + 1, f.files.len());
        let own = Opts { file: o.file.join(file), name: Some(name.clone()), ..o.clone() };
        if let Err(e) = safe(|| one(root, dir, name, &own, Some(&pack))) {
            println!("  Failed: {e:#}");
            failed.push(shown);
        }
    }
    println!("\nImported {} of {} files from {}", f.files.len() - failed.len(), f.files.len(), o.file.display());
    for t in &f.twins {
        println!("  Skipped {}: the same thing is there in a better format", t.display());
    }
    if let [first, rest @ ..] = &f.scenes[..] {
        let more = if rest.is_empty() { String::new() } else { format!(" and {} more scenes", rest.len()) };
        println!(
            "  Not taken: {}{more}. A scene comes by itself, with all its models: skald import FILE --scene NAME",
            first.display()
        );
    }
    if !foreign.is_empty() && only.is_none() {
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
        sort(files.iter().map(PathBuf::from).collect(), front, &HashMap::new())
    }
    #[test]
    fn every_file_gets_a_name_of_its_own() {
        let f = named(&["b/Chair.fbx", "a/Chair.fbx", "a/Table 1.glb", "walk.bvh", "run.vrma", "wood.png"], None);
        let names: Vec<&str> = f.files.iter().map(|f| f.1.as_str()).collect();
        assert_eq!(names, ["run", "walk", "chair", "table_1", "b_chair"]);
        assert!(f.foreign.is_empty() && f.twins.is_empty());
        assert_eq!(named(&["a/x.obj"], Some("pack")).files[0].1, "pack_x");
        let f = named(&["a/x.obj", "x.obj"], None);
        let names: Vec<&str> = f.files.iter().map(|f| f.1.as_str()).collect();
        assert_eq!(names, ["x", "a_x"], "the upper one comes first");
        let f = named(&["con.glb", "日本.glb", "Größe 1.obj"], None);
        let names: Vec<&str> = f.files.iter().map(|f| f.1.as_str()).collect();
        assert_eq!(names, ["model_con", "groesse_1", "model"], "every name works as a file");
    }
    #[test]
    fn names_stay_when_a_file_joins() {
        let dir = std::env::temp_dir().join(format!("skald_folder_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("pack")).unwrap();
        let of = |f: &str| record::Record { file: format!("pack/{f}"), ..Default::default() };
        let old = record::All::from([("x".to_string(), of("a/x.obj")), ("lamp".into(), of("y.obj"))]);
        record::save(&dir, &old).unwrap();
        let all: Vec<PathBuf> = ["x.obj", "a/x.obj", "y.obj"].map(PathBuf::from).to_vec();
        let old = before(&dir, &dir.join("pack"), &all).unwrap();
        // `y` hieß von Hand anders, das gilt nur für seinen eigenen Auftrag
        let names: Vec<(String, String)> =
            sort(all, None, &old).files.into_iter().map(|(p, n)| (p.to_string_lossy().replace('\\', "/"), n)).collect();
        let is = |p: &str, n: &str| names.contains(&(p.into(), n.into()));
        assert!(is("a/x.obj", "x") && is("x.obj", "x_2") && is("y.obj", "y"), "{names:?}");
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn things_from_another_folder_keep_their_names() {
        let dir = std::env::temp_dir().join(format!("skald_folder_two_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("old")).unwrap();
        std::fs::write(dir.join("old/x.obj"), "").unwrap();
        let of = |f: &str| record::Record { file: f.into(), ..Default::default() };
        let old = record::All::from([("x".to_string(), of("old/x.obj")), ("y".into(), of("gone/y.obj"))]);
        record::save(&dir, &old).unwrap();
        let all: Vec<PathBuf> = ["x.obj", "y.obj"].map(PathBuf::from).to_vec();
        let old = before(&dir, &dir.join("pack"), &all).unwrap();
        let names: Vec<String> = sort(all, None, &old).files.into_iter().map(|f| f.1).collect();
        assert_eq!(names, ["x_2", "y"], "the file of y is gone, so it moved here");
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn the_best_format_wins() {
        let f = named(&["x.obj", "x.FBX", "x.glb", "y.obj", "x.blend", "z.blend", "level.tscn"], None);
        assert_eq!(f.scenes, [PathBuf::from("level.tscn")]);
        let files: Vec<_> = f.files.iter().map(|f| f.0.to_string_lossy().into_owned()).collect();
        assert_eq!((files, f.twins.len()), (vec!["x.glb".to_string(), "y.obj".into()], 2));
        assert_eq!(f.foreign, BTreeMap::from([("blend".to_string(), 2)]));
    }
}

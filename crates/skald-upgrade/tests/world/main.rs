#[path = "../help/mod.rs"]
mod help;
mod things;

use help::{ENGINE, after, root};
use skald_files::Workspace;
use skald_scene::{EntityDesc, SceneDesc, object::Place};
use skald_ui::Folder;
use skald_upgrade::{Files, files, plan};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::Arc,
};
use things::Thing;

fn games() -> Vec<PathBuf> {
    let kinds = std::fs::read_dir(root().join("crates/skald-start/games")).unwrap().map(|d| d.unwrap().path());
    let mut all: Vec<PathBuf> = kinds.filter(|d| d.join("game.toml").exists()).collect();
    all.sort();
    all.push(root().join("tests/lab"));
    all
}
fn folder(game: &std::path::Path) -> Folder {
    let name = format!("../{}", game.strip_prefix(root()).unwrap().display());
    let folder = Folder::open(&Workspace::flat(root()), &name).unwrap();
    overlay(&folder, &Files::new());
    folder
}
fn upgraded(game: &std::path::Path) -> Files {
    let before = files(game).unwrap();
    after(&before, &plan(&before, ENGINE, true).unwrap())
}
fn overlay(folder: &Folder, files: &Files) {
    let text = |bytes: &Vec<u8>| -> Arc<str> { Arc::from(&*String::from_utf8_lossy(bytes)) };
    let tables = files.iter().filter(|(f, _)| f.ends_with(".toml") && *f != "game.toml");
    let mut all: BTreeMap<_, _> = tables.map(|(f, t)| (f.clone(), text(t))).collect();
    all.extend(pictures(&folder.game).into_iter().map(|p| (p, Arc::from(""))));
    folder.unsaved.replace(all);
}
fn pictures(game: &std::path::Path) -> Vec<String> {
    let files = files(game).unwrap();
    let scenes = files.iter().filter(|(f, _)| f.starts_with("scenes/")).map(|(_, t)| String::from_utf8_lossy(t));
    let names = |text: &str| -> Vec<String> {
        let after = text.split("texture = \"").skip(1).filter_map(|t| t.split('"').next());
        after.map(|n| format!("lights/{n}.png")).collect()
    };
    scenes.flat_map(|t| names(&t)).collect()
}
fn read(folder: &Folder, files: &Files, scene: &str) -> Result<Vec<Thing>, String> {
    overlay(folder, files);
    let mut scene = SceneDesc::load(folder, scene).map_err(|e| format!("{e:#}"))?;
    let wheels = scene.vehicle.iter().flat_map(|v| v.wheel.iter().map(|w| w.on.clone()));
    let wheels: BTreeSet<String> = wheels.filter(|on| !on.is_empty()).collect();
    let empty = things::thing(EntityDesc::default(), String::new(), Place::default()).value;
    let mut all = things::all(&mut scene);
    all.iter_mut().for_each(|t| t.more = t.value == empty || wheels.contains(&t.name));
    Ok(all)
}
fn every_scene(check: impl Fn(&Folder, &Files, &str) -> Result<usize, String>) {
    let (mut wrong, mut count) = (vec![], 0);
    for game in games() {
        let (folder, files) = (folder(&game), upgraded(&game));
        for scene in folder.list("scenes", "toml") {
            match check(&folder, &files, &scene) {
                Ok(n) => count += n,
                Err(e) => wrong.push(format!("{} {scene}: {e}", game.display())),
            }
        }
    }
    println!("{count} things compared");
    assert!(wrong.is_empty(), "{} scenes differ:\n{}", wrong.len(), wrong.join("\n"));
    assert!(count > 1000, "only {count} things were compared");
}

#[test]
fn a_moved_or_changed_thing_is_noticed() {
    let game = root().join("crates/skald-start/games/thirdperson");
    let (folder, files) = (folder(&game), upgraded(&game));
    let old = read(&folder, &Files::new(), "start").unwrap();
    let new = || read(&folder, &files, "start").unwrap();
    let last = new().iter().rposition(|t| !t.more).unwrap();
    things::compare(&old, &new()).unwrap();
    let mut moved = new();
    moved[last].at.pos.x += 0.001;
    assert!(things::compare(&old, &moved).is_err());
    let mut other = new();
    other[last].value["glow"] = 0.5.into();
    assert!(things::compare(&old, &other).is_err());
    let mut fewer = new();
    fewer.remove(last);
    assert!(things::compare(&old[1..], &new()).is_err() && things::compare(&old, &fewer).is_err());
}

#[test]
fn the_engine_reads_every_upgraded_scene_as_the_same_world() {
    every_scene(|folder, files, scene| {
        let old = read(folder, &Files::new(), scene).map_err(|e| format!("the old form: {e}"))?;
        let new = read(folder, files, scene).map_err(|e| format!("the new form: {e}"))?;
        things::compare(&old, &new).map(|()| old.len())
    });
}

#[path = "../help/mod.rs"]
mod help;
mod read;
mod shim;
mod things;

use help::{ENGINE, after, root};
use skald_files::Workspace;
use skald_scene::SceneDesc;
use skald_ui::Folder;
use skald_upgrade::{Files, OBJECTS, files, plan};
use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

fn games() -> Vec<PathBuf> {
    let kinds = std::fs::read_dir(root().join("crates/skald-start/games")).unwrap().map(|d| d.unwrap().path());
    let mut all: Vec<PathBuf> = kinds.filter(|d| d.join("game.toml").exists()).collect();
    all.sort();
    all.push(root().join("tests/lab"));
    all
}
fn folder(game: &std::path::Path) -> Folder {
    let (space, name) = Workspace::of(root(), game);
    Folder::open(&space, &name).unwrap()
}
fn upgraded(game: &std::path::Path) -> Files {
    let before = files(game).unwrap();
    after(&before, &plan(&before, ENGINE, true).unwrap())
}
fn overlay(folder: &Folder, files: &Files) {
    let text = |bytes: &Vec<u8>| -> Arc<str> { Arc::from(&*String::from_utf8_lossy(bytes)) };
    let tables = files.iter().filter(|(f, _)| f.ends_with(".toml") && *f != "game.toml");
    folder.unsaved.replace(tables.map(|(f, t)| (f.clone(), text(t))).collect::<BTreeMap<_, _>>());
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
fn every_scene_is_the_same_world_after_the_upgrade() {
    every_scene(|folder, files, scene| {
        let mut old = SceneDesc::load(folder, scene).map_err(|e| format!("the old form does not load: {e:#}"))?;
        let old = things::old(&mut old);
        let list = SceneDesc::files(folder, scene);
        let new = read::new(files, &list)?;
        things::compare(&old, &new).map(|()| old.len())
    });
}

#[test]
fn the_engine_reads_every_upgraded_scene_as_the_same_world() {
    if !OBJECTS {
        let folder = folder(&root().join("tests/lab"));
        let hall = "[[object]]\nname = \"a\"\n";
        folder.unsaved.replace(BTreeMap::from([("scenes/hall.toml".to_string(), Arc::from(hall))]));
        let reads = SceneDesc::load(&folder, "hall").is_ok();
        assert!(!reads, "The engine reads objects now: set OBJECTS to true in crates/skald-upgrade/src/lib.rs");
        return;
    }
    every_scene(|folder, files, scene| {
        let load = |form: &str| SceneDesc::load(folder, scene).map_err(|e| format!("the {form} form: {e:#}"));
        folder.unsaved.replace(BTreeMap::new());
        let old = things::old(&mut load("old")?);
        overlay(folder, files);
        let new = things::old(&mut load("new")?);
        things::compare(&old, &new).map(|()| old.len())
    });
}

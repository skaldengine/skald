mod support;

use skald_edit::{Project, json};
use support::Place;

const SCENE: &str = "[env]\nfog = 0.01\n\n[[entity]]\nname = \"held\"\nmodel = \"mann\"\n";
const ROCKS: &str = "[[entity]]\nname = \"rock\"\nmodel = \"rock\"\n";

fn changed(name: &str) -> (Place, Project) {
    let g = Place::new(name, &[("scenes/valley.toml", SCENE), ("scenes/valley/rocks.toml", ROCKS)]);
    let mut p = Project::new(g.game());
    p.open_scene("valley").unwrap();
    for n in ["held", "rock"] {
        let id = p.find("valley", n).unwrap();
        p.set(id, "pos", json!([1, 2, 3])).unwrap();
    }
    (g, p)
}
fn block(g: &Place, file: &str) {
    let f = g.game().join(file);
    std::fs::remove_file(&f).unwrap();
    std::fs::create_dir(&f).unwrap();
}

#[test]
fn one_bad_file_does_not_stop_the_others() {
    let (g, mut p) = changed("lock");
    block(&g, "scenes/valley.toml");
    let e = format!("{:#}", p.save().unwrap_err());
    assert!(e.contains("scenes/valley.toml") && e.contains("Saved: scenes/valley/rocks.toml"), "{e}");
    assert_eq!(p.unsaved_files(), ["scenes/valley.toml"]);
    let t = std::fs::read_to_string(g.game().join("scenes/valley/rocks.toml")).unwrap();
    assert!(t.contains("pos = [1, 2, 3]"), "{t}");
}
#[test]
fn restored_work_is_one_step() {
    let (g, p) = changed("take_back");
    let side = g.0.join("side.json");
    p.autosave(&side).unwrap();
    let mut p = Project::new(g.game());
    p.open_scene("valley").unwrap();
    assert_eq!(p.restore(&side).unwrap().len(), 2);
    assert_eq!((p.steps().1, p.unsaved_files().len()), (1, 2));
    p.undo();
    assert!(!p.is_dirty());
}
#[test]
fn what_can_be_restored_comes_back() {
    let (g, p) = changed("half");
    let side = g.0.join("side.json");
    p.autosave(&side).unwrap();
    block(&g, "scenes/valley/rocks.toml");
    let mut p = Project::new(g.game());
    p.open("scenes/valley.toml").unwrap();
    assert!(p.restore(&side).is_err());
    assert_eq!(p.unsaved_files(), ["scenes/valley.toml"]);
}
#[test]
fn only_files_of_the_game_are_opened_and_made() {
    let scene = "[[prefab]]\nprefab = \"../../../notes\"\n";
    let g = Place::new("names", &[("scenes/valley.toml", scene)]);
    std::fs::write(g.0.join("notes.toml"), "a = 1\n").unwrap();
    let mut p = Project::new(g.game());
    p.open_scene("valley").unwrap();
    assert_eq!(p.files().collect::<Vec<_>>(), ["scenes/valley.toml"]);
    let whole = g.0.join("notes.toml").to_string_lossy().into_owned();
    for name in ["../../notes.toml", whole.as_str()] {
        let e = format!("{:#}", p.open(name).unwrap_err());
        assert!(e.contains("does not name a file of the game"), "{e}");
        assert!(p.create(name).is_err() && p.open_or_create(name).is_err(), "{name}");
    }
    assert!(p.unsaved_files().is_empty());
}

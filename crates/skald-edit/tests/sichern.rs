//! Speichern und Zurückholen, wenn eine der Dateien nicht mitspielt: Die anderen sind trotzdem in Sicherheit.
mod hilfe;

use hilfe::Place;
use skald_edit::{Project, json};

const SCENE: &str = "[env]\nfog = 0.01\n\n[[entity]]\nname = \"held\"\nmodel = \"mann\"\n";
const ROCKS: &str = "[[entity]]\nname = \"fels\"\nmodel = \"fels\"\n";

/// Beide Dateien der Szene sind geändert und nicht gespeichert
fn changed(name: &str) -> (Place, Project) {
    let g = Place::new(name, &[("scenes/tal.toml", SCENE), ("scenes/tal/rocks.toml", ROCKS)]);
    let mut p = Project::new(g.game());
    p.open_scene("tal").unwrap();
    for n in ["held", "fels"] {
        let id = p.find("tal", n).unwrap();
        p.set(id, "pos", json!([1, 2, 3])).unwrap();
    }
    (g, p)
}
/// Statt der Datei liegt dort ein Ordner: Sie lässt sich weder lesen noch schreiben
fn block(g: &Place, file: &str) {
    let f = g.game().join(file);
    std::fs::remove_file(&f).unwrap();
    std::fs::create_dir(&f).unwrap();
}

#[test]
fn one_bad_file_does_not_stop_the_others() {
    let (g, mut p) = changed("sperre");
    block(&g, "scenes/tal.toml");
    let e = format!("{:#}", p.save().unwrap_err());
    assert!(e.contains("scenes/tal.toml") && e.contains("Saved: scenes/tal/rocks.toml"), "{e}");
    assert_eq!(p.unsaved_files(), ["scenes/tal.toml"]);
    let t = std::fs::read_to_string(g.game().join("scenes/tal/rocks.toml")).unwrap();
    assert!(t.contains("pos = [1, 2, 3]"), "{t}");
}
#[test]
fn restored_work_is_one_step() {
    let (g, p) = changed("zurueckholen");
    let side = g.0.join("side.json");
    p.autosave(&side).unwrap();
    let mut p = Project::new(g.game());
    p.open_scene("tal").unwrap();
    assert_eq!(p.restore(&side).unwrap().len(), 2);
    assert_eq!((p.steps().1, p.unsaved_files().len()), (1, 2));
    p.undo();
    assert!(!p.is_dirty());
}
#[test]
fn what_can_be_restored_comes_back() {
    let (g, p) = changed("halb");
    let side = g.0.join("side.json");
    p.autosave(&side).unwrap();
    block(&g, "scenes/tal/rocks.toml");
    let mut p = Project::new(g.game());
    p.open("scenes/tal.toml").unwrap();
    assert!(p.restore(&side).is_err());
    assert_eq!(p.unsaved_files(), ["scenes/tal.toml"]);
}

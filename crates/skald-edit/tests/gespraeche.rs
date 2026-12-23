//! Gespräche sind kein TOML, aber Rückgängig, Zusammenführen und Speichern gelten auch für sie.
mod hilfe;

use hilfe::Place;
use skald_edit::Project;

const TALK: &str = "// Am Tor\n== start\nWache: Halt!\n-> frage\n\n== frage\n* Warum?\n    Wache: Darum.\n-> end\n";
const FILE: &str = "dialogue/tor.talk";

fn gate(name: &str) -> (Place, Project) {
    let g = Place::new(name, &[(FILE, TALK)]);
    let mut p = Project::new(g.game());
    p.open(FILE).unwrap();
    (g, p)
}

#[test]
fn a_node_is_rewritten_and_comes_back() {
    let (g, mut p) = gate("knoten");
    let id = p.table(FILE, "frage").unwrap();
    assert_eq!((p.line(id), p.is_dirty()), (Some(6), false));
    p.set_source(id, "== frage\n* Warum?\n    -> neu\n\n== neu\nWache: Weil ich es sage.").unwrap();
    assert!(p.table(FILE, "neu").is_some());
    assert_eq!((p.table(FILE, "frage"), p.steps().1), (Some(id), 1));
    assert_eq!(p.save().unwrap().files, [FILE]);
    assert!(g.read(FILE).ends_with("== neu\nWache: Weil ich es sage.\n"));
    p.undo();
    assert_eq!(p.text(FILE).unwrap(), TALK);
}
#[test]
fn two_people_write_different_nodes() {
    let (g, mut p) = gate("zu_zweit");
    let (a, b) = (p.table(FILE, "start").unwrap(), p.table(FILE, "frage").unwrap());
    p.set_source(a, "// Am Tor\n== start\nWache: Wer da?\n-> frage\n\n").unwrap();
    g.write(FILE, &TALK.replace("Darum.", "Befehl."));
    assert!(p.refresh().unwrap().conflicts.is_empty());
    let t = p.text(FILE).unwrap();
    assert!(t.contains("Wer da?") && t.contains("Befehl.") && p.exists(b), "{t}");
    // Beide denselben: Niemandes Arbeit geht still verloren
    p.set_source(b, "== frage\n-> end\n").unwrap();
    g.write(FILE, &TALK.replace("Darum.", "Weil."));
    let r = p.refresh().unwrap();
    assert_eq!((r.conflicts.len(), r.conflicts[0].thing), (1, b));
    p.settle(b, true).unwrap();
    assert!(p.text(FILE).unwrap().contains("Weil.") && p.text(FILE).unwrap().contains("Wer da?"));
}

mod support;

use skald_edit::{PlayChange, PlayWhat, Played, Project, ThingId, ThingKind, json};
use support::Place;

const SCENE: &str = "[env]\nfog = 0.01\n\n[[entity]]\nname = \"lamp\" # by the door\nmodel = \"lamp\"\npos = [0, 1, 2]\nlight = { power = 3, range = 4 }\n\n[[entity]]\nname = \"box\"\nmodel = \"box\"\npos = [1, 0, 0]\n\n[[place]]\nmodel = \"stone\"\nrows = \"\"\"\n1 0 1\n2 0 2\n\"\"\"\n";
const FILE: &str = "scenes/valley.toml";

fn open(name: &str) -> (Place, Project) {
    let g = Place::new(&format!("play_{name}"), &[(FILE, SCENE), ("scripts/valley.luau", "print(1)\n")]);
    let mut p = Project::new(g.game());
    p.open_scene("valley").unwrap();
    (g, p)
}
fn find(p: &Project, name: &str) -> ThingId {
    p.find("valley", name).unwrap()
}
fn text(p: &Project) -> String {
    p.text(FILE).unwrap()
}
fn key(c: &PlayChange) -> &str {
    if let PlayWhat::Key(k) = &c.what { k } else { "" }
}
fn change_five(p: &mut Project) -> Played {
    let (lamp, object) = (find(p, "lamp"), find(p, "box"));
    p.begin_trial();
    p.set(lamp, "light.power", json!(9)).unwrap();
    p.set(lamp, "light.power", json!(7)).unwrap();
    p.set(lamp, "pos", json!([5, 1, 2])).unwrap();
    p.set(object, "tint", json!([1, 0, 0])).unwrap();
    p.set(p.table(FILE, "env").unwrap(), "fog", json!(0.5)).unwrap();
    p.add(FILE, ThingKind::Entity, json!({"name": "new", "model": "tree"}), Some(lamp)).unwrap();
    p.end_trial().unwrap()
}

#[test]
fn a_stop_brings_back_exactly_what_was_there() {
    let (_g, mut p) = open("back");
    let lamp = find(&p, "lamp");
    p.set(lamp, "glow", json!(2)).unwrap();
    p.set(lamp, "glow", json!(3)).unwrap();
    p.undo();
    let (before, steps) = (text(&p), p.step_ids());
    let played = change_five(&mut p);
    assert_eq!((text(&p), p.step_ids()), (before, steps));
    assert_eq!(played.changes.len(), 5, "{:?}", played.changes);
    assert_eq!(p.redo().as_deref(), Some("Set glow"));
    assert_eq!(p.get(lamp, "glow"), Some(json!(3)));
}
#[test]
fn of_five_changes_exactly_the_three_kept_are_in_the_file() {
    let (g, mut p) = open("three");
    let played = change_five(&mut p);
    let ticked: Vec<bool> =
        played.changes.iter().map(|c| matches!(key(c), "light.power" | "tint") || c.what == PlayWhat::Added).collect();
    assert_eq!(p.keep_played(&played, &ticked).unwrap(), 3);
    assert_eq!(p.steps().0.last().unwrap().0, "Keep 3 changes from playing");
    p.save().unwrap();
    let want = SCENE
        .replace("power = 3", "power = 7")
        .replace("range = 4 }\n", "range = 4 }\n\n[[entity]]\nname = \"new\"\nmodel = \"tree\"\n")
        .replace("pos = [1, 0, 0]\n", "pos = [1, 0, 0]\ntint = [1, 0, 0]\n");
    assert_eq!(g.read(FILE), want);
    p.undo();
    assert_eq!(text(&p), SCENE);
}
#[test]
fn everything_kept_is_the_text_that_was_played() {
    let (_g, mut p) = open("all");
    let (lamp, object) = (find(&p, "lamp"), find(&p, "box"));
    p.begin_trial();
    p.delete(&[object.into()]).unwrap();
    p.unset(lamp, "light").unwrap();
    let place = p.scene("valley").into_iter().find(|t| !p.rows(*t).is_empty()).unwrap();
    let first = p.rows(place)[0];
    p.delete(&[skald_edit::Item::row(place, first)]).unwrap();
    let after = text(&p);
    let played = p.end_trial().unwrap();
    let what: Vec<&PlayWhat> = played.changes.iter().map(|c| &c.what).collect();
    assert_eq!(what, [&PlayWhat::Key("light".into()), &PlayWhat::Rows, &PlayWhat::Removed]);
    p.keep_played(&played, &[true; 3]).unwrap();
    assert_eq!(text(&p), after);
    p.drop_played(&played).unwrap();
    assert_eq!(text(&p), SCENE);
    p.undo();
    assert_eq!(text(&p), after);
}
#[test]
fn one_line_of_many_can_be_kept_alone() {
    let (_g, mut p) = open("alone");
    let played = change_five(&mut p);
    for k in 0..played.changes.len() {
        let mut ticked = [false; 5];
        ticked[k] = true;
        assert_eq!(p.keep_played(&played, &ticked).unwrap(), 1, "{k}");
        assert_ne!(text(&p), SCENE, "{k}");
        p.undo();
        assert_eq!(text(&p), SCENE, "{k}");
    }
}
#[test]
fn what_others_change_meanwhile_stays_and_is_named() {
    let (g, mut p) = open("others");
    let lamp = find(&p, "lamp");
    p.begin_trial();
    p.set(lamp, "light.power", json!(9)).unwrap();
    g.write(FILE, &SCENE.replace("power = 3", "power = 5").replace("fog = 0.01", "fog = 0.2"));
    p.refresh().unwrap();
    p.set(lamp, "pos", json!([5, 1, 2])).unwrap();
    assert_eq!(p.trial_changes().len(), 2);
    let played = p.end_trial().unwrap();
    assert_eq!(p.get(lamp, "light.power"), Some(json!(5)));
    assert_eq!(p.get(p.table(FILE, "env").unwrap(), "fog"), Some(json!(0.2)));
    assert!(p.steps().0.last().unwrap().1);
    let power = played.changes.iter().find(|c| key(c) == "light.power").unwrap();
    assert_eq!((&power.old, &power.new, &power.meanwhile), (&json!(3), &json!(9), &Some(json!(5))));
    let ticked: Vec<bool> = played.changes.iter().map(|c| c.meanwhile.is_none()).collect();
    p.keep_played(&played, &ticked).unwrap();
    assert_eq!((p.get(lamp, "light.power"), p.get(lamp, "pos")), (Some(json!(5)), Some(json!([5, 1, 2]))));
    assert!(p.conflicts().is_empty());
}
#[test]
fn nothing_from_before_can_be_undone_while_playing() {
    let (_g, mut p) = open("floor");
    let lamp = find(&p, "lamp");
    p.set(lamp, "glow", json!(2)).unwrap();
    p.begin_trial();
    p.set(lamp, "glow", json!(4)).unwrap();
    assert!(p.undo().is_some() && p.undo().is_none());
    assert_eq!(p.get(lamp, "glow"), Some(json!(2)));
    assert!(p.end_trial().unwrap().changes.is_empty());
    assert!(p.undo().is_some());
    assert_eq!(p.get(lamp, "glow"), None);
}
#[test]
fn scripts_written_while_playing_are_saved_and_the_scene_is_not() {
    let (g, mut p) = open("scripts");
    let lamp = find(&p, "lamp");
    p.begin_trial();
    p.open("scripts/valley.luau").unwrap();
    p.set_text("scripts/valley.luau", "print(2)\n").unwrap();
    p.set(lamp, "glow", json!(2)).unwrap();
    assert_eq!(p.save().unwrap().files, ["scripts/valley.luau"]);
    assert_eq!((g.read(FILE).as_str(), g.read("scripts/valley.luau").as_str()), (SCENE, "print(2)\n"));
    let played = p.end_trial().unwrap();
    assert_eq!(played.changes.len(), 1);
    assert_eq!(p.text("scripts/valley.luau").as_deref(), Some("print(2)\n"));
    assert!(!p.is_dirty());
}
#[test]
fn a_new_file_and_what_moved_into_it_are_lines() {
    let (_g, mut p) = open("files");
    let object = find(&p, "box");
    p.begin_trial();
    p.create("scenes/valley/more.toml").unwrap();
    p.move_to(&[object], "scenes/valley/more.toml", None).unwrap();
    let played = p.end_trial().unwrap();
    assert!(!p.has("scenes/valley/more.toml"));
    let moved = PlayWhat::Moved("scenes/valley/more.toml".into());
    let ticked: Vec<bool> = played.changes.iter().map(|c| c.what == moved).collect();
    assert_eq!(ticked.iter().filter(|t| **t).count(), 1, "{:?}", played.changes);
    p.keep_played(&played, &ticked).unwrap();
    assert_eq!(p.info(object).unwrap().file, "scenes/valley/more.toml");
    assert!(!text(&p).contains("box"));
}
#[test]
fn a_crash_while_playing_loses_nothing() {
    let (g, mut p) = open("crash");
    let (side, unsaved) = (g.0.join("played.json"), g.0.join("unsaved.json"));
    let lamp = find(&p, "lamp");
    p.begin_trial();
    p.write_trial(&side).unwrap();
    assert!(!side.exists());
    p.set(lamp, "pos", json!([5, 1, 2])).unwrap();
    p.write_trial(&side).unwrap();
    p.autosave(&unsaved).unwrap();
    assert!(side.exists() && !unsaved.exists());

    let mut p = Project::new(g.game());
    p.open_scene("valley").unwrap();
    let (played, missed) = p.read_trial(&side).unwrap();
    assert!(missed.is_empty(), "{missed:?}");
    assert_eq!((text(&p).as_str(), played.changes.len(), key(&played.changes[0])), (SCENE, 1, "pos"));
    p.keep_played(&played, &[true]).unwrap();
    assert_eq!(p.get(find(&p, "lamp"), "pos"), Some(json!([5, 1, 2])));

    let mut p = Project::new(g.game());
    g.write(FILE, &SCENE.replace("fog = 0.01", "fog = 0.2"));
    p.open_scene("valley").unwrap();
    let (played, missed) = p.read_trial(&side).unwrap();
    assert!(played.changes.is_empty() && missed.len() == 1 && missed[0].contains("changed since then"));
}
#[test]
fn a_change_at_a_part_goes_into_this_copy_or_into_the_prefab() {
    let hut = "[[entity]]\nname = \"lamp\"\nmodel = \"lamp\"\nlight = { power = 3 }\n";
    let scene = "[[prefab]]\nname = \"a\"\nprefab = \"hut\"\npos = [0, 0, 0]\n\n[[prefab]]\nname = \"b\"\nprefab = \"hut\"\npos = [9, 0, 0]\n";
    let g = Place::new("play_spread", &[(FILE, scene), ("prefabs/hut.toml", hut)]);
    let mut p = Project::new(g.game());
    p.open_scene("valley").unwrap();
    let a = find(&p, "a");
    p.begin_trial();
    p.set_part(a, "lamp", "light.power", json!(9)).unwrap();
    p.set(a, "pos", json!([1, 0, 0])).unwrap();
    let played = p.end_trial().unwrap();
    assert_eq!(played.changes.iter().map(key).collect::<Vec<_>>(), ["pos", "set.lamp.light.power"]);
    assert_eq!(p.spread(&played.changes[1]).unwrap().copies, 2);
    assert!(p.spread(&played.changes[0]).is_none());

    assert_eq!(p.keep_played_spread(&played, &[true; 2], &[false, true]).unwrap(), 2);
    assert_eq!(p.text("prefabs/hut.toml").unwrap(), hut.replace("power = 3", "power = 9"));
    assert_eq!(text(&p), scene.replace("[0, 0, 0]", "[1, 0, 0]"));
    p.undo();
    assert_eq!((p.text("prefabs/hut.toml").unwrap().as_str(), text(&p).as_str()), (hut, scene));
    p.keep_played(&played, &[true; 2]).unwrap();
    assert_eq!(p.part(a, "lamp", "light.power"), Some(json!(9)));
    assert_eq!(p.text("prefabs/hut.toml").unwrap(), hut);
}
#[test]
fn a_change_taken_back_by_hand_is_no_line() {
    let (_g, mut p) = open("twice");
    let lamp = find(&p, "lamp");
    p.begin_trial();
    p.set(lamp, "glow", json!(4)).unwrap();
    p.unset(lamp, "glow").unwrap();
    p.set(lamp, "pos", json!([8, 1, 2])).unwrap();
    p.set(lamp, "pos", json!([0, 1, 2])).unwrap();
    assert_eq!(p.trial_changes(), vec![]);
    assert!(p.end_trial().unwrap().changes.is_empty());
}

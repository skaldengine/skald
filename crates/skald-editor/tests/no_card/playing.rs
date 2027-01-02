use super::Hand;
use skald_edit::{Item, ThingKind, json};
use skald_editor::{
    egui::{PointerButton, pos2},
    play::Mode,
};

fn play(h: &mut Hand, change: impl FnOnce(&mut Hand)) {
    h.shell.ed.begin_changes();
    h.shell.ed.play.mode = Mode::Running;
    change(h);
    h.frames(4);
    h.shell.ed.play.mode = Mode::Edit;
    let played = h.shell.ed.docs.p.end_trial();
    h.shell.ed.end_changes(played);
    h.frames(4);
}
fn glow(h: &Hand, it: Item) -> f64 {
    h.shell.ed.docs.p.value(it, "glow").and_then(|v| v.as_f64()).unwrap()
}
fn two_changes(h: &mut Hand) -> Item {
    let (it, pedestal) = (h.named("crystal").unwrap(), h.named("pedestal").unwrap());
    play(h, |h| {
        let p = &mut h.shell.ed.docs.p;
        p.set(it, "glow", 3.0.into()).unwrap();
        p.delete(&[pedestal]).unwrap();
    });
    it
}

fn list(h: &mut Hand) {
    h.shell.ed.show.push("changes".into());
    h.frames(8);
}

#[test]
fn a_line_in_the_picture_asks_what_stays() {
    let mut h = Hand::new();
    let it = h.named("crystal").unwrap();
    let change = |h: &mut Hand| {
        h.shell.ed.docs.p.set(it, "glow", 3.0.into()).unwrap();
    };
    play(&mut h, change);
    h.at("1 change while playing");
    h.at("crystal, Glow 0.8 → 3");
    h.picture("play_note");
    assert!(!h.sees("Show all"));
    h.click("Discard");
    assert_eq!(glow(&h, it), 0.8);
    assert!(!h.sees("while playing"));
    h.shell.ed.prefs.play_tick_none = true;
    play(&mut h, change);
    h.click("Keep");
    assert_eq!(glow(&h, it), 3.0);
    h.at("Kept 1 change");
    h.shell.ed.prefs.play_tick_none = false;
    h.key("Ctrl+Z");
    two_changes(&mut h);
    h.click("Show all");
    h.at("Keep 2");
}
#[test]
fn the_game_comes_to_the_front_and_goes_again() {
    let mut h = Hand::new();
    let shows = |h: &Hand, title: &str| !h.shell.elements().all(title, Some("panel")).is_empty();
    for (id, title) in [("viewport", "Scene"), ("scripts", "Scripts")] {
        h.shell.ed.show.push(id.into());
        h.frames(4);
        h.shell.ed.call_game();
        h.frames(4);
        assert!(shows(&h, "Game") && !shows(&h, title), "{title} is still in front");
        h.shell.ed.leave_game();
        h.frames(4);
        assert!(shows(&h, title) && !shows(&h, "Game"), "{title} is not back");
    }
    h.shell.ed.call_game();
    h.frames(4);
    h.shell.ed.show.push("scripts".into());
    h.frames(4);
    h.shell.ed.leave_game();
    h.frames(4);
    assert!(shows(&h, "Scripts"), "what was opened while playing stays");
}
#[test]
fn what_is_ticked_after_playing_stays() {
    let mut h = Hand::new();
    let it = two_changes(&mut h);
    list(&mut h);
    h.picture("play_changes");
    h.at("Play changes  2");
    h.at("Keep 2");
    assert_eq!((glow(&h, it), h.named("pedestal")), (3.0, None));
    let left = h.shell.find_text("What is ticked is visible").unwrap().left();
    let row = h.at("deleted").y;
    h.click_at(pos2(left + 10.0, row), PointerButton::Primary);
    assert!(h.named("pedestal").is_some());
    h.click("Keep 1");
    assert_eq!(glow(&h, it), 3.0);
    h.at("Nothing to decide");
    h.key("Ctrl+Z");
    assert_eq!(glow(&h, it), 0.8);
    assert!(h.named("pedestal").is_some());
}
#[test]
fn discarded_changes_come_back_with_undo() {
    let mut h = Hand::new();
    let it = two_changes(&mut h);
    list(&mut h);
    h.click("Discard all");
    assert_eq!(glow(&h, it), 0.8);
    assert!(h.named("pedestal").is_some());
    h.key("Ctrl+Z");
    assert_eq!((glow(&h, it), h.named("pedestal")), (3.0, None));
    h.at("Keep 2");
}
#[test]
fn whoever_goes_on_working_keeps_what_is_ticked() {
    let mut h = Hand::new();
    let it = two_changes(&mut h);
    h.shell.ed.docs.p.set(it, "glow", 5.0.into()).unwrap();
    list(&mut h);
    h.at("Nothing to decide");
    assert_eq!((glow(&h, it), h.named("pedestal")), (5.0, None));
}
#[test]
fn one_click_brings_a_change_at_a_part_to_every_copy() {
    let mut h = Hand::new();
    let file = "prefabs/editor_test_played.toml";
    let made = h.shell.ed.edit("Build", |p| {
        p.create(file)?;
        p.insert(file, None, "[[entity]]\nname = \"lamp\"\nmodel = \"pedestal\"\nlight = { power = 3 }\n")?;
        let two = |x: f32| json!({ "prefab": "editor_test_played", "pos": [x, 0, 0] });
        let mut copy = |x| p.add("scenes/editor.toml", ThingKind::Prefab, two(x), None);
        Ok([copy(0.0)?, copy(3.0)?])
    });
    let [a, _] = made.unwrap();
    let lamp = h.shell.ed.docs.p.parts(a)[0];
    play(&mut h, |h| h.shell.ed.docs.p.set_part(a, "lamp", "light.power", json!(9)).unwrap());
    let powers = |h: &Hand| {
        let p = &h.shell.ed.docs.p;
        [p.get(lamp, "light.power"), p.part(a, "lamp", "light.power")]
    };
    assert_eq!(powers(&h), [Some(json!(3)), Some(json!(9))]);
    list(&mut h);
    h.click("Only this copy");
    h.frames(4);
    h.picture("play_spread");
    assert_eq!(powers(&h), [Some(json!(9)), None]);
    h.click("All 2 copies");
    h.frames(4);
    assert_eq!(powers(&h), [Some(json!(3)), Some(json!(9))]);
}
#[test]
fn nothing_is_ticked_by_itself_on_wish() {
    let mut h = Hand::new();
    h.shell.ed.prefs.play_tick_none = true;
    let it = two_changes(&mut h);
    list(&mut h);
    h.at("Keep 0");
    assert_eq!(glow(&h, it), 0.8);
    (h.shell.ed.prefs.play_tick_none, h.shell.ed.prefs.play_keep) = (false, true);
    let it = two_changes(&mut h);
    assert_eq!(glow(&h, it), 3.0);
    h.at("Kept 2 changes");
}

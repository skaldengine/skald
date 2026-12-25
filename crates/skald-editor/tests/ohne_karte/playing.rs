use super::Hand;
use skald_edit::Item;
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
    h.frames(8);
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

#[test]
fn what_is_ticked_after_playing_stays() {
    let mut h = Hand::new();
    let it = two_changes(&mut h);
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
    h.frames(4);
    h.at("Nothing to decide");
    assert_eq!((glow(&h, it), h.named("pedestal")), (5.0, None));
}
#[test]
fn nothing_is_ticked_by_itself_on_wish() {
    let mut h = Hand::new();
    h.shell.ed.prefs.play_tick_none = true;
    let it = two_changes(&mut h);
    h.at("Keep 0");
    assert_eq!(glow(&h, it), 0.8);
    (h.shell.ed.prefs.play_tick_none, h.shell.ed.prefs.play_keep) = (false, true);
    let it = two_changes(&mut h);
    assert_eq!(glow(&h, it), 3.0);
    h.at("Kept 2 changes");
}

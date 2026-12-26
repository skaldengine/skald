use super::Hand;
use skald_editor::{egui::vec2, skald_edit::json};

#[test]
fn a_conversation_is_a_graph_and_its_text_can_be_changed() {
    let mut h = Hand::new();
    assert!(h.shell.ed.open_story("dialogue/camp.talk"));
    h.frames(6);
    h.picture("talk");
    h.click(skald_editor::theme::icons::CORNERS_OUT);
    h.frames(4);
    h.picture("talk_whole");
    h.click("promise");
    h.frames(4);
    h.picture("talk_node");
    let at = h.at("== promise") + vec2(30.0, 0.0);
    h.click_at(at, skald_editor::egui::PointerButton::Primary);
    h.key("Ctrl+End");
    h.write("\n: The wind turns.");
    let text = |h: &Hand| h.shell.ed.docs.p.text("dialogue/camp.talk").unwrap();
    assert!(!text(&h).contains("The wind turns"), "half a sentence must not reach the game");
    h.key("Ctrl+Enter");
    assert!(text(&h).contains(": The wind turns.\n"));
    h.shell.ed.docs.p.undo();
    assert!(!text(&h).contains("The wind turns"));
}
fn half_a_sentence() -> Hand {
    let mut h = Hand::new();
    assert!(h.shell.ed.open_story("dialogue/camp.talk"));
    h.frames(6);
    type_into_promise(&mut h);
    h
}
pub(super) fn type_into_promise(h: &mut Hand) {
    h.click(skald_editor::theme::icons::CORNERS_OUT);
    h.frames(4);
    h.click("promise");
    h.frames(4);
    h.click_at(h.at("== promise") + vec2(30.0, 0.0), skald_editor::egui::PointerButton::Primary);
    h.key("Ctrl+End");
    h.write("\n: The wind turns.");
    assert!(!h.shell.ed.docs.p.is_dirty());
}
fn is_asked_with_the_text(h: &mut Hand) {
    h.frames(3);
    h.at("Save before quitting?");
    assert!(h.shell.ed.docs.p.text("dialogue/camp.talk").unwrap().contains(": The wind turns.\n"));
    assert!(!h.shell.ed.asked().contains(&skald_editor::Ask::Quit));
}
#[test]
fn closing_the_window_takes_over_what_is_being_typed() {
    let mut h = half_a_sentence();
    h.shell.quit();
    is_asked_with_the_text(&mut h);
}
#[test]
fn the_shortcut_for_quitting_takes_over_what_is_being_typed() {
    let mut h = half_a_sentence();
    h.key("Ctrl+Q");
    is_asked_with_the_text(&mut h);
}
#[test]
fn a_quest_shows_its_steps_and_facts_can_be_set() {
    let mut h = Hand::new();
    h.shell.ed.open_story("quests/beacon.toml");
    h.frames(6);
    h.picture("quest");
    h.click("wood");
    assert!(h.sees("What to do"));
    h.picture("quest_step");
    h.shell.ed.open_story("facts.toml");
    h.frames(4);
    assert!(h.sees("beacon.lit"));
    h.picture("facts");
    let p = &mut h.shell.ed.docs.p;
    let t = p.table("facts.toml", "beacon").unwrap();
    assert!(p.get(t, "lit").is_some_and(|v| v == json!(false) || v.is_object()));
}

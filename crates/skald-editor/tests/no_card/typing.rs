use super::{
    Hand,
    objects::{Place, street},
    story::type_into_promise,
};

const FILE: &str = "dialogue/camp.talk";
const TALK: &str = "\
== start
Ketil: Come closer.
-> promise

== promise
Ketil: Then take wood.
-> end
";

fn camp(name: &str) -> (Place, Hand) {
    let (place, mut h) = street(name, &[("scenes/street.toml", "[[object]]\nname = \"one\"\n"), (FILE, TALK)]);
    assert!(h.shell.ed.open_story(FILE));
    h.frames(6);
    (place, h)
}
fn camp_in_two_windows(name: &str) -> (Place, Hand) {
    let (place, mut h) = camp(name);
    h.shell.detach("story");
    h.win = 1;
    h.frames(6);
    type_into_promise(&mut h);
    (place, h)
}
fn text(h: &Hand) -> String {
    h.shell.ed.docs.p.text(FILE).unwrap()
}
fn saved(h: &Hand) -> String {
    std::fs::read_to_string(h.shell.ed.docs.p.game().join(FILE)).unwrap()
}

#[test]
fn saving_takes_over_what_is_being_typed_and_one_types_on() {
    let (_place, mut h) = camp("typing-save");
    type_into_promise(&mut h);
    h.key("Ctrl+S");
    assert!(saved(&h).contains(": The wind turns.\n"));
    h.write("\n: It stops.");
    assert!(!text(&h).contains("It stops"));
    h.key("Ctrl+S");
    assert!(saved(&h).contains(": The wind turns.\n: It stops.\n"), "{}", saved(&h));
}
#[test]
fn a_window_that_closes_gives_what_was_being_typed_in_it() {
    let (_place, mut h) = camp_in_two_windows("typing-close");
    assert!(!h.shell.may_close(1));
    assert_eq!(h.shell.closing(), None);
    h.frames(1);
    assert_eq!(h.shell.closing(), Some(1));
    h.shell.close(1);
    h.win = 0;
    h.frames(2);
    assert!(text(&h).contains(": The wind turns.\n"));
    assert_eq!(saved(&h), TALK);
}
#[test]
fn text_typed_in_one_window_is_there_when_another_one_saves() {
    let (_place, mut h) = camp_in_two_windows("typing-other");
    h.shell.enter(1);
    assert!(!h.shell.owes(1), "the window one types in keeps its text");
    h.shell.enter(0);
    assert_eq!(h.shell.order(), [1, 0], "who owes a text is drawn first");
    h.frames(1);
    assert_eq!(h.shell.order(), [0, 1]);
    h.win = 0;
    h.key("Ctrl+S");
    assert!(saved(&h).contains(": The wind turns.\n"));
}

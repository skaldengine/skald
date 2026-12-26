use super::{
    Hand,
    objects::{panel, pick, street},
};
use skald_edit::{Item, Value, actions::Author, json};
use skald_editor::elements::Element;

const LAMP: &str = "[[object]]\nname = \"lamp\"\npos = [1, 0, 0]\nlight.power = 6\n";
const SCENE: &str = "scenes/street.toml";

fn does(h: &mut Hand, by: &Author, item: Item, key: &str, value: Value) {
    let ed = &mut h.shell.ed;
    let before = ed.docs.p.step_id();
    let label = format!("Set {key}");
    ed.docs.p.signed(by, |p| p.transact(&label, |p| p.set(item, key, value))).unwrap();
    ed.heed_others(before);
    h.frames(4);
}
fn find(h: &Hand, window: &str, kind: &str, name: &str) -> Option<Element> {
    panel(h, window).all(name, Some(kind)).first().map(|e| (*e).clone())
}
fn search(h: &mut Hand, text: &str) {
    let field = find(h, "Hierarchy", "field", "").unwrap().rect.center();
    h.click_at(field, skald_editor::egui::PointerButton::Primary);
    h.key("Ctrl+A");
    h.key("Delete");
    h.write(text);
    h.frames(4);
}

#[test]
fn what_an_agent_changed_carries_its_name_everywhere() {
    let two = format!("{LAMP}\n[[object]]\nname = \"bench\"\n");
    let (_place, mut h) = street("authors", &[(SCENE, &two)]);
    let lamp = pick(&mut h, "lamp");
    does(&mut h, &Author::agent("Claude"), lamp, "light.power", json!(9));

    let row = find(&h, "Hierarchy", "row", "lamp").unwrap();
    assert_eq!(row.by.as_deref(), Some("agent"), "{row}");
    assert_eq!(find(&h, "Hierarchy", "row", "bench").unwrap().by, None);
    let field = find(&h, "Inspector", "text", "Power").unwrap();
    assert_eq!((field.by.as_deref(), field.was.as_deref()), (Some("agent"), Some("6")), "{field}");
    assert_eq!(field.to_string().trim(), "text \"Power\" by agent was \"6\"");
    h.shell.ed.show.push("history".into());
    h.frames(8);
    let step = find(&h, "History", "row", "Set light.power").unwrap();
    assert_eq!(step.by.as_deref(), Some("agent"), "{step}");

    h.shell.ed.show.push("outline".into());
    h.frames(8);
    for (words, lamp, bench) in [
        ("by:agent", true, false),
        ("by:claude", true, false),
        ("by:file", false, false),
        ("is:agent", true, false),
        ("-by:agent", false, true),
    ] {
        search(&mut h, words);
        let seen = ["lamp", "bench"].map(|name| find(&h, "Hierarchy", "row", name).is_some());
        assert_eq!(seen, [lamp, bench], "{words}");
    }
}
#[test]
fn the_mark_goes_with_the_change() {
    let (_place, mut h) = street("marks", &[(SCENE, LAMP)]);
    let lamp = pick(&mut h, "lamp");
    does(&mut h, &Author::agent("Claude"), lamp, "light.power", json!(9));
    let marked = |h: &Hand| find(h, "Hierarchy", "row", "lamp").unwrap().by.is_some();
    assert!(marked(&h));
    h.key("Ctrl+Z");
    assert!(!marked(&h) && h.shell.ed.review.is_empty());
    h.key("Ctrl+Y");
    assert!(marked(&h));
    does(&mut h, &Author::human(), lamp, "pos", json!([2, 0, 0]));
    let of = |h: &Hand, name: &str| find(h, "Inspector", "text", name).unwrap().by;
    assert_eq!((of(&h, "Power").as_deref(), of(&h, "Position")), (Some("agent"), None));
}

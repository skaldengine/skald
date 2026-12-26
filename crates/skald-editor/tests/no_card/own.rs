use super::{
    Hand,
    objects::{Place, pick, street},
    together::{LAMP, SCENE, does},
};
use skald_edit::{Item, Value, actions::Author, json};

fn both(name: &str) -> (Place, Hand, Item) {
    let (place, mut h) = street(name, &[(SCENE, LAMP)]);
    let lamp = pick(&mut h, "lamp");
    does(&mut h, &Author::human(), lamp, "pos", json!([2, 0, 0]));
    does(&mut h, &Author::human(), lamp, "light.power", json!(7));
    does(&mut h, &Author::agent("Claude"), lamp, "light.power", json!(9));
    does(&mut h, &Author::agent("Claude"), lamp, "light.range", json!(12));
    (place, h, lamp)
}
fn now(h: &Hand, lamp: Item) -> [Option<Value>; 3] {
    ["pos", "light.power", "light.range"].map(|key| h.shell.ed.docs.p.get(lamp, key))
}

#[test]
fn the_key_asks_before_it_takes_back_what_an_agent_changed_since() {
    let (_place, mut h, lamp) = both("own_asks");
    let (range, before) = (Some(json!(12)), now(&h, lamp));
    h.key("Ctrl+Z");
    assert!(h.shell.find_text("Claude changed this after you").is_some());
    h.click("Cancel");
    assert_eq!(now(&h, lamp), before);

    h.key("Ctrl+Z");
    h.click("Leave that alone");
    assert_eq!(now(&h, lamp), before);
    assert!(h.shell.find_text("Left alone").is_some());
    h.key("Ctrl+Z");
    assert_eq!(now(&h, lamp), [Some(json!([1, 0, 0])), Some(json!(9)), range]);
    assert_eq!(h.shell.ed.review.len(), 1);
}
#[test]
fn what_was_taken_back_anyway_comes_back_with_redo() {
    let (_place, mut h, lamp) = both("own_anyway");
    let before = now(&h, lamp);
    h.key("Ctrl+Z");
    h.click("Take back anyway");
    assert_eq!(now(&h, lamp), [Some(json!([2, 0, 0])), Some(json!(6)), Some(json!(12))]);
    h.key("Ctrl+Y");
    assert_eq!(now(&h, lamp), before);
}
#[test]
fn an_agent_does_not_take_away_what_can_be_done_again() {
    let (_place, mut h, lamp) = both("own_again");
    h.key("Ctrl+Z");
    h.click("Leave that alone");
    h.key("Ctrl+Z");
    does(&mut h, &Author::agent("Claude"), lamp, "light.range", json!(20));
    h.key("Ctrl+Y");
    assert_eq!(now(&h, lamp), [Some(json!([2, 0, 0])), Some(json!(9)), Some(json!(20))]);
}

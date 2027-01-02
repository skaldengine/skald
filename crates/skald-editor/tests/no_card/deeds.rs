use super::{
    Hand,
    objects::{panel, pick, street},
};
use skald_editor::{
    asset::{Asset, AssetKind},
    drag::Load,
    egui::{DragAndDrop, Event, Modifiers, PointerButton, pos2},
};

const STREET: &str = "scenes/street.toml";
const TWO: &str = "[[object]]\nname = \"cart\"\npos = [4, 0, 0]\nrot = [90, 0, 0]\n\n\
                   [[object]]\nname = \"lamp\"\npos = [1, 2, 0]\n";

fn now(h: &Hand) -> String {
    h.shell.ed.docs.p.text(STREET).unwrap()
}
fn one(kind: AssetKind, name: &str) -> Asset {
    Asset { kind, name: name.into() }
}
fn press(h: &mut Hand, name: &str, kind: &str) {
    let all = h.shell.elements();
    let hits = all.all(name, Some(kind));
    let at = hits.iter().rev().find(|e| e.visible).unwrap_or_else(|| panic!("there is no {kind} '{name}'\n{all}"));
    let at = at.rect.center();
    h.click_at(at, PointerButton::Primary);
}
fn component(h: &mut Hand, name: &str) {
    press(h, "Object", "button");
    let at = h.shell.elements().all("Component", Some("button"))[0].rect.center();
    h.events.push(Event::PointerMoved(at));
    h.frames(30);
    press(h, name, "button");
    h.frames(4);
}
fn drop_on(h: &mut Hand, load: Load, name: &str) {
    let to = panel(h, "Hierarchy").all(name, Some("row"))[0].rect.center();
    let from = pos2(600.0, h.size[1] as f32 - 6.0);
    let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
    h.events.push(Event::PointerMoved(from));
    h.frames(2);
    h.events.push(Event::PointerButton { pos: from, button, pressed: true, modifiers });
    h.frames(1);
    DragAndDrop::set_payload(&h.shell.wins[0].ctx, load);
    h.events.push(Event::PointerMoved(to));
    h.frames(3);
    h.events.push(Event::PointerButton { pos: to, button, pressed: false, modifiers });
    h.frames(4);
}

#[test]
fn a_new_script_is_a_component_at_once() {
    let (_place, mut h) = street("script", &[(STREET, TWO)]);
    pick(&mut h, "lamp");
    press(&mut h, "Add component", "button");
    press(&mut h, "New script", "button");
    h.write("spin");
    h.key("Enter");
    h.frames(4);
    let file = "scripts/components/spin.luau";
    let text = h.shell.ed.docs.p.text(file).unwrap();
    assert!(text.contains("local Spin = component({})"), "{text}");
    assert!(now(&h).ends_with("pos = [1, 2, 0]\nspin = true\n"), "{}", now(&h));
    assert!(h.shell.find_text("does not exist").is_none());
    assert_eq!(panel(&h, "Inspector").all("Spin", Some("section")).len(), 1);
    h.shell.ed.run("edit.undo");
    h.frames(4);
    assert_eq!((now(&h).as_str(), h.shell.ed.docs.p.text(file)), (TWO, None));
}
#[test]
fn a_copy_is_pasted_below_another_object() {
    let (_place, mut h) = street("below", &[(STREET, TWO)]);
    pick(&mut h, "lamp");
    h.key("Ctrl+C");
    pick(&mut h, "cart");
    h.shell.ed.run("edit.paste_child");
    h.frames(4);
    assert!(now(&h).contains("name = \"cart/lamp\"\npos = [1, 2, 0]"), "{}", now(&h));
    assert_eq!(panel(&h, "Hierarchy").all("lamp", Some("row")).len(), 2);
    h.key("Ctrl+Z");
    assert_eq!(now(&h), TWO);
}
#[test]
fn the_menu_of_components_gives_one_to_the_selection() {
    let (_place, mut h) = street("menu", &[(STREET, TWO)]);
    let lamp = pick(&mut h, "lamp");
    component(&mut h, "Light");
    assert!(now(&h).ends_with("light = true\n"), "{}", now(&h));
    assert_eq!(h.shell.ed.select.items(), [lamp]);
    h.key("Ctrl+Z");
    component(&mut h, "Model");
    assert_eq!(now(&h), TWO);
    assert!(!panel(&h, "Inspector").all("Do not add it", Some("button")).is_empty(), "{}", panel(&h, "Inspector"));
}
#[test]
fn files_are_dropped_on_an_object() {
    let post = "[root]\nmodel = \"post\"\n";
    let (_place, mut h) = street("drop", &[(STREET, TWO), ("prefabs/post.toml", post)]);
    drop_on(&mut h, Load::Files(vec!["scripts/components/driver.luau".into()]), "lamp");
    assert!(now(&h).ends_with("pos = [1, 2, 0]\ndriver = true\n"), "{}", now(&h));
    h.key("Ctrl+Z");
    for (asset, line) in [
        (one(AssetKind::Model, "crate"), "name = \"cart/crate\"\nmodel = \"crate\""),
        (one(AssetKind::Prefab, "post"), "name = \"cart/post\"\nprefab = \"post\""),
    ] {
        drop_on(&mut h, Load::Assets(vec![asset]), "cart");
        assert!(now(&h).contains(line), "{}", now(&h));
        h.key("Ctrl+Z");
        assert_eq!(now(&h), TWO);
    }
}
#[test]
fn the_place_of_a_child_is_shown_and_changed_in_the_world() {
    let text = TWO.replace("\"lamp\"", "\"cart/lamp\"");
    let (_place, mut h) = street("world", &[(STREET, &text)]);
    pick(&mut h, "cart/lamp");
    let value = |h: &Hand, nth: usize| panel(h, "Inspector").all("In the world", Some("number"))[nth].value.clone();
    press(&mut h, "Show the place in the world", "button");
    let seen = [0, 1, 2].map(|n| value(&h, n).unwrap_or_default());
    assert_eq!(seen, ["4 m", "2 m", "-1 m"].map(String::from));
    let x = panel(&h, "Inspector").all("In the world", Some("number"))[0].rect.center();
    h.click_at(x, PointerButton::Primary);
    h.key("Ctrl+A");
    h.write("6");
    h.key("Enter");
    assert!(now(&h).contains("name = \"cart/lamp\"\npos = [1, 2, 2]"), "{}", now(&h));
    h.key("Ctrl+Z");
    assert_eq!(now(&h), text);
}
#[test]
fn eye_and_lock_belong_to_one_part_of_a_copy() {
    let post = "[root]\nmodel = \"post\"\n\n[[object]]\nname = \"flame\"\n\n[[object]]\nname = \"sign\"\n";
    let text = "[[object]]\nname = \"west\"\nprefab = \"post\"\n";
    let (_place, mut h) = street("parts", &[(STREET, text), ("prefabs/post.toml", post)]);
    let (sign, flame, west) = (pick(&mut h, "west/sign"), pick(&mut h, "west/flame"), pick(&mut h, "west"));
    pick(&mut h, "west/flame");
    h.shell.ed.run("edit.hide");
    h.frames(4);
    let s = &h.shell.ed.select;
    assert_eq!([flame, sign, west].map(|i| s.is_hidden(i)), [true, false, false]);
    let row = panel(&h, "Hierarchy").all("sign", Some("row"))[0].rect.center();
    h.events.push(Event::PointerMoved(row));
    h.frames(3);
    press(&mut h, "Lock sign", "button");
    let s = &h.shell.ed.select;
    assert_eq!([flame, sign, west].map(|i| s.is_locked(i)), [false, true, false]);
    pick(&mut h, "west");
    h.shell.ed.run("edit.hide");
    h.frames(4);
    assert!([flame, sign, west].iter().all(|i| h.shell.ed.select.is_hidden(*i)));
    assert_eq!(now(&h), text);
}

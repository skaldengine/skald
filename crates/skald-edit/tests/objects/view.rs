use super::{act, game, street};
use glam::DVec3;
use serde_json::json;
use skald_edit::{Item, Project};
use std::sync::Arc;

const STREET: &str = "scenes/street.toml";

fn item(p: &Project, path: &str) -> Item {
    let all = p.objects(STREET).unwrap();
    p.object_item(&all, all.at(path).unwrap_or_else(|| panic!("there is no {path}"))).unwrap()
}

#[test]
fn a_part_of_a_copy_is_read_and_changed_like_any_object() {
    let (_place, mut p) = street("view_part");
    p.open_scene("street").unwrap();
    let lamp = item(&p, "taxi/lamp_l");
    assert!(lamp.is_part() && p.exists(lamp));
    assert_eq!(p.value(lamp, "light.power"), Some(json!(90)));
    assert_eq!(p.value(lamp, "light.range"), Some(json!(70)));
    assert_eq!(p.get(lamp, "light.range"), None);
    p.set(lamp, "light.range", json!(20)).unwrap();
    assert_eq!(p.get(lamp, "light.range"), Some(json!(20)));
    assert!(p.text(STREET).unwrap().contains("set.\"lamp_l\".light.range = 20"), "{}", p.text(STREET).unwrap());
    p.unset(lamp, "light.power").unwrap();
    assert_eq!(p.value(lamp, "light.power"), Some(json!(160)));
    p.undo();
    p.undo();
    assert_eq!(p.value(lamp, "light.range"), Some(json!(70)));
}
#[test]
fn values_leave_the_tree_alone_and_names_do_not() {
    let (_place, mut p) = street("view_held");
    p.open_scene("street").unwrap();
    let before = p.objects(STREET).unwrap();
    act(&mut p, "object.set", json!({"what": "taxi", "key": "pos", "value": [1, 2, 3]}));
    assert!(Arc::ptr_eq(&before, &p.objects(STREET).unwrap()));
    let part = item(&p, "taxi/lamp_l");
    act(&mut p, "object.rename", json!({"what": "patrol", "name": "police"}));
    let after = p.objects(STREET).unwrap();
    assert!(!Arc::ptr_eq(&before, &after) && after.at("police").is_some());
    assert_eq!(item(&p, "taxi/lamp_l"), part);
    act(&mut p, "object.delete", json!({"what": "taxi/lamp_l"}));
    assert!(!p.exists(part));
}
#[test]
fn it_knows_what_a_copy_has_other_than_its_prefab() {
    let (_place, mut p) = street("view_differs");
    p.open_scene("street").unwrap();
    let all = p.objects(STREET).unwrap();
    let at = |path: &str| all.at(path).unwrap();
    let lamp = at("taxi/lamp_l");
    assert!(p.differs(&all, lamp) && !p.differs(&all, at("taxi/lamp_r")) && !p.differs(&all, at("patrol")));
    assert!(all.is_added(at("taxi/flag")) && !all.is_added(at("taxi")));
    assert_eq!(p.prefab_values(&all, lamp).unwrap().get("light.power"), Some(json!(160)));
    assert_eq!(p.written_values(&all, lamp).get("light.power"), Some(json!(90)));
    assert!(p.written_values(&all, lamp).get("light.range").is_none());
    assert_eq!(all.word(at("taxi/lamp_r"), lamp), "lamp_l");
    assert_eq!(all.named(at("taxi/lamp_r"), "lamp_l"), Some(lamp));
}
#[test]
fn an_object_is_placed_in_the_world_below_a_turned_parent() {
    let text = "[[object]]\nname = \"arm\"\npos = [1, 0, 0]\nrot = [90, 0, 0]\nscale = 2\n\n\
        [[object]]\nname = \"arm/hand\"\npos = [0, 0, -1]\n";
    let (_place, mut p) = game("view_world", &[("scenes/street.toml", text)]);
    p.open_scene("street").unwrap();
    let hand = item(&p, "arm/hand");
    let at = p.world_place(hand).unwrap();
    assert!(at.pos.abs_diff_eq(DVec3::new(-1.0, 0.0, 0.0), 1e-6), "{at:?}");
    assert_eq!((at.deg.x.round(), at.scale), (90.0, DVec3::splat(2.0)));
    p.place_in_world(hand, Some(DVec3::new(1.0, 0.0, 4.0)), None, None).unwrap();
    let moved = p.world_place(hand).unwrap();
    assert!(moved.pos.abs_diff_eq(DVec3::new(1.0, 0.0, 4.0), 1e-4), "{moved:?}");
    assert_eq!(p.value(hand, "pos"), Some(json!([-2, 0, 0])));
    assert_eq!((p.get(hand, "rot"), p.get(hand, "scale")), (None, None));
}

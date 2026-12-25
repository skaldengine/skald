use super::*;
use crate::{
    assets::Assets,
    scene::{ColliderDesc, EntityDesc, SceneDesc},
};

const NAMES: [&str; 6] = ["house", "room", "lamp", "car", "wheel", "crate"];

fn world() -> World {
    World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap()
}
fn hang(w: &mut World, id: u32, up: u32, pos: Vec3) {
    w.hang_below(id, Some(up), Place::at(pos), AttachTo::Root).unwrap();
}
fn at(w: &World, name: &str) -> u32 {
    w.find(name).unwrap_or_else(|| panic!("there is no '{name}'"))
}
fn scene() -> World {
    let mut w = world();
    for name in NAMES {
        let block = ColliderDesc { shape: "box".into(), size: vec![0.5; 3], ..Default::default() };
        let (collider, mass) = if name == "crate" { (Some(block), 5.0) } else { (None, 0.0) };
        let d = EntityDesc { name: name.into(), pos: Vec3::Y * 9.0, collider, mass, ..Default::default() };
        w.spawn(&d).unwrap();
    }
    let [house, room, lamp, car, wheel] = [0, 1, 2, 3, 4].map(|k| at(&w, NAMES[k]));
    hang(&mut w, room, house, Vec3::X);
    hang(&mut w, lamp, room, Vec3::Y);
    hang(&mut w, wheel, car, Vec3::Z);
    w.settle();
    let born = w.entities.iter().map(|e| (e.id, e.name.clone())).collect();
    w.watch("bare", born);
    w
}
fn written(w: &World) -> Entry {
    w.note("bare").done()
}
fn load(saved: Value) -> World {
    let mut w = scene();
    w.store.insert("_world".into(), json!({"bare": saved}));
    w.restore_place("bare");
    w.settle();
    w
}
fn again(w: &World) -> World {
    let text = serde_json::to_string(&written(w)).unwrap();
    load(serde_json::from_str(&text).unwrap())
}
type State = (String, Option<String>, AttachTo, bool, [f32; 10]);
fn state(w: &World) -> Vec<State> {
    let name = |id: u32| w.get(id).unwrap().name.clone();
    let one = |e: &Entity| {
        let (link, p) = (w.tree.link(e.id), e.world_place());
        let place = [&p.pos.to_array()[..], &p.rot.to_array(), &p.scale.to_array()].concat();
        (e.name.clone(), link.parent.map(name), link.socket, link.active, place.try_into().unwrap())
    };
    let mut all: Vec<State> = w.entities.iter().map(one).collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}
fn is_alike(a: &World, b: &World) {
    let (a, b) = (state(a), state(b));
    assert_eq!(a.len(), b.len(), "{a:?}\n{b:?}");
    for (a, b) in a.iter().zip(&b) {
        assert_eq!((&a.0, &a.1, a.2, a.3), (&b.0, &b.1, b.2, b.3));
        assert!(a.4.iter().zip(b.4).all(|(a, b)| (a - b).abs() < 1e-3), "{a:?}\n{b:?}");
    }
}
fn made(w: &mut World, name: &str, pos: Vec3) -> u32 {
    w.spawn(&EntityDesc { name: name.into(), pos, save: true, ..Default::default() }).unwrap()
}

#[test]
fn three_levels_come_back_and_only_what_differs_is_written() {
    let mut w = scene();
    assert!(written(&w).is_empty());
    let (house, lamp) = (at(&w, "house"), at(&w, "lamp"));
    let turned = Place { pos: Vec3::new(4.0, 0.0, 2.0), rot: Quat::from_rotation_y(0.7), scale: Vec3::splat(2.0) };
    w.place_object(house, turned);
    w.settle();
    assert_eq!(written(&w).keys().collect::<Vec<_>>(), ["house"]);
    is_alike(&w, &again(&w));
    w.place_locally(lamp, Place::at(Vec3::new(0.25, 0.5, 0.125)));
    w.settle();
    let m = written(&w);
    assert_eq!(m.keys().collect::<Vec<_>>(), ["house", "lamp"]);
    assert_eq!(m["lamp"]["held"]["local"]["pos"], json!([0.25, 0.5, 0.125]));
    assert!(m["lamp"].get("pos").is_none());
    is_alike(&w, &again(&w));
}
#[test]
fn a_new_parent_a_removed_parent_and_what_is_off_come_back() {
    let mut w = scene();
    let [house, room, lamp, car, wheel, crate_] = NAMES.map(|n| at(&w, n));
    w.place_object(car, Place::at(Vec3::new(7.0, 1.0, 0.0)));
    hang(&mut w, lamp, wheel, Vec3::X * 3.0);
    w.let_go(room);
    hang(&mut w, house, room, Vec3::X * 2.0);
    w.hang_in_place(crate_, Some(car)).unwrap();
    w.activate(wheel, false).unwrap();
    w.settle();
    let new = again(&w);
    is_alike(&w, &new);
    assert!(new.get(at(&new, "lamp")).unwrap().is_off() && !new.get(at(&new, "car")).unwrap().is_off());
    assert!(new.hung(at(&new, "crate")).is_none(), "a body stays free");
    assert_eq!(written(&new), written(&w), "saving again writes the same");
}
#[test]
fn a_body_below_a_folder_keeps_its_own_place() {
    let mut w = scene();
    let (car, crate_) = (at(&w, "car"), at(&w, "crate"));
    w.hang_in_place(crate_, Some(car)).unwrap();
    w.get_mut(crate_).unwrap().pos = Vec3::new(1.0, 2.0, 3.0);
    w.place_object(car, Place::at(Vec3::new(-20.0, 1.0, 0.0)));
    w.settle();
    let new = again(&w);
    is_alike(&w, &new);
    assert_eq!(new.get(at(&new, "crate")).unwrap().pos, Vec3::new(1.0, 2.0, 3.0));
}
#[test]
fn what_scripts_made_comes_back_with_its_parent() {
    let mut w = scene();
    let names = ["tip", "blade", "sword"];
    let [tip, blade, sword] = names.map(|n| made(&mut w, n, Vec3::Y));
    let car = at(&w, "car");
    hang(&mut w, sword, car, Vec3::X);
    hang(&mut w, blade, sword, Vec3::Y);
    hang(&mut w, tip, blade, Vec3::Z);
    w.activate(blade, false).unwrap();
    w.settle();
    is_alike(&w, &again(&w));
}
#[test]
fn what_hangs_below_something_unsaved_is_kept_where_it_is() {
    let mut w = scene();
    let own = w.spawn(&EntityDesc { name: "ghost".into(), ..Default::default() }).unwrap();
    w.get_mut(own).unwrap().pos = Vec3::X * 30.0;
    let (lamp, sword) = (at(&w, "lamp"), made(&mut w, "sword", Vec3::ZERO));
    hang(&mut w, lamp, own, Vec3::Y);
    hang(&mut w, sword, own, Vec3::Z);
    w.settle();
    let new = again(&w);
    for (name, pos) in [("lamp", Vec3::new(30.0, 1.0, 0.0)), ("sword", Vec3::new(30.0, 0.0, 1.0))] {
        let e = new.get(at(&new, name)).unwrap();
        assert!(e.pos.abs_diff_eq(pos, 1e-3) && !e.is_child(), "{name} is at {}", e.pos);
    }
}
fn below(by: &str) -> Value {
    json!({"by": by, "at": "below", "local": {"pos": [0, 1, 0], "rot": [0, 0, 0, 1], "scale": [1, 1, 1]}})
}
fn new(name: &str) -> Value {
    serde_json::to_value(EntityDesc { name: name.into(), save: true, ..Default::default() }).unwrap()
}
#[test]
fn what_is_saved_below_something_missing_is_left_out() {
    let w = load(json!({
        "+1": {"new": new("tip"), "held": below("+2")},
        "+2": {"new": new("sword"), "held": below("knight")},
        "+3": {"new": new("flag"), "held": below("car")},
        "lamp": {"held": below("knight"), "glow": 2.0},
    }));
    assert!(w.find("tip").is_none() && w.find("sword").is_none());
    assert_eq!(w.tree.parent(at(&w, "flag")), Some(at(&w, "car")));
    let lamp = at(&w, "lamp");
    assert_eq!((w.tree.parent(lamp), w.get(lamp).unwrap().glow), (Some(at(&w, "room")), 2.0));
}
#[test]
fn circles_and_nonsense_end_with_a_whole_world() {
    let w = load(json!({
        "house": {"held": below("lamp")},
        "room": {"held": below("room")},
        "car": {"held": below("wheel")},
        "wheel": {"held": below("car")},
        "+1": {"new": new("a"), "held": below("+2")},
        "+2": {"new": new("b"), "held": below("+1")},
        "crate": {"held": {"by": 5, "at": "nose", "local": "here"}, "active": "perhaps"},
    }));
    assert_eq!(w.entities.len(), NAMES.len() + 2);
    for e in w.entities.iter() {
        assert!(w.tree.above(e.id).count() < 6 && is_sound(e.world_place()), "{}", e.name);
    }
    for local in [
        json!({"pos": [1e30, 0, 0], "rot": [0, 0, 0, 1], "scale": [1, 1, 1]}),
        json!({"pos": [0, 0, 0], "rot": [0, 0, 0, 0], "scale": [0, 0, 0]}),
        json!([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]),
        json!([1, 2, 3]),
        json!(null),
    ] {
        let w = load(json!({"lamp": {"held": {"by": "car", "at": "below", "local": local}}}));
        assert!(w.entities.iter().all(|e| is_sound(e.world_place())), "{local}");
    }
}
#[test]
fn a_chain_that_is_too_long_and_very_many_children_are_no_trouble() {
    let mut all = Entry::new();
    for k in 0..200 {
        let by = if k == 0 { "car".into() } else { format!("+{}", k - 1) };
        all.insert(format!("+{k}"), json!({"new": new(""), "held": below(&by)}));
    }
    let w = load(Value::Object(all));
    assert_eq!(w.entities.len(), NAMES.len() + 200);
    assert!(w.entities.iter().all(|e| w.tree.above(e.id).count() < crate::scene::object::DEPTH));
    let many = |by: &str| {
        let one = |k: usize| (format!("+{k}"), json!({"new": new(""), "held": below(by)}));
        load(Value::Object((0..20_000).map(one).collect()))
    };
    let w = many("car");
    assert_eq!(w.tree.children(at(&w, "car")).len(), 20_001);
    assert_eq!(many("knight").entities.len(), NAMES.len());
}
#[test]
fn a_saved_game_of_today_still_loads() {
    let matrix =
        Mat4::from_scale_rotation_translation(Vec3::splat(2.0), Quat::from_rotation_y(0.5), Vec3::new(1.0, 2.0, 3.0));
    let held = |at: &str| json!({"by": "car", "at": at, "local": matrix.to_cols_array()});
    let w = load(json!({
        "car": {"pos": [5.0, 0.0, 0.0]},
        "crate": {"held": held("root"), "scale": [2.0, 2.0, 2.0]},
        "lamp": {"held": held("hand1")},
        "room": {"free": true, "pos": [0.0, 3.0, 0.0]},
    }));
    let link = w.tree.link(at(&w, "crate"));
    assert_eq!((link.parent, link.socket), (Some(at(&w, "car")), AttachTo::Fixed));
    let place = w.get(at(&w, "crate")).unwrap().world_place();
    assert!(place.pos.abs_diff_eq(Vec3::new(6.0, 2.0, 3.0), 1e-3) && (place.scale.x - 2.0).abs() < 1e-3);
    assert_eq!(w.tree.link(at(&w, "lamp")).socket, AttachTo::Hand(1));
    let room = w.get(at(&w, "room")).unwrap();
    assert!(!room.is_child() && room.pos == Vec3::new(0.0, 3.0, 0.0));
}

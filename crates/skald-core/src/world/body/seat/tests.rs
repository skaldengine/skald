use crate::{
    assets::Assets,
    input::Input,
    phys::Seat,
    scene::{ColliderDesc, EntityDesc, JointDesc, SceneDesc, VehicleDesc, WheelDesc, object::Place},
    world::{AttachTo, Stir, World},
};
use glam::{Quat, Vec3};

pub fn world() -> World {
    World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap()
}
pub fn run(w: &mut World, steps: usize) {
    for _ in 0..steps {
        w.begin(Input { dt: 1.0 / 60.0, ..Default::default() });
        w.step();
    }
}
pub fn block(half: [f32; 3]) -> ColliderDesc {
    ColliderDesc { shape: "box".into(), size: half.to_vec(), ..Default::default() }
}
pub fn thing(w: &mut World, name: &str, pos: Vec3, mass: f32, collider: Option<ColliderDesc>) -> u32 {
    w.spawn(&EntityDesc { name: name.into(), pos, mass, collider, ..Default::default() }).unwrap()
}
pub fn cube(w: &mut World, name: &str, pos: Vec3, mass: f32) -> u32 {
    thing(w, name, pos, mass, Some(block([0.5; 3])))
}
pub fn hang(w: &mut World, id: u32, parent: u32, at: Vec3) {
    w.hang_below(id, Some(parent), Place::at(at), AttachTo::Root).unwrap();
}
pub fn pos(w: &World, id: u32) -> Vec3 {
    w.get(id).unwrap().pos
}
pub fn above(w: &World, x: f32) -> Option<u32> {
    w.phys.ray(Vec3::new(x, 30.0, 0.0), Vec3::NEG_Y, 29.9, None).map(|h| h.entity)
}
pub fn speed(w: &World, id: u32) -> Vec3 {
    w.phys.motion(id).unwrap().0
}

#[test]
fn a_collider_without_a_body_above_stays_fixed_and_moves_along() {
    let mut w = world();
    let lift = thing(&mut w, "lift", Vec3::Y * 2.0, 0.0, None);
    let step = cube(&mut w, "step", Vec3::ZERO, 0.0);
    hang(&mut w, step, lift, Vec3::X * 4.0);
    assert_eq!(w.phys.seat(step), Seat::Own);
    run(&mut w, 1);
    assert_eq!(above(&w, 4.0), Some(step));
    w.get_mut(lift).unwrap().pos = Vec3::new(3.0, 2.0, 0.0);
    run(&mut w, 2);
    assert_eq!((above(&w, 7.0), above(&w, 4.0)), (Some(step), None));
    assert!(!w.phys.is_loose(step));
}
#[test]
fn a_collider_below_a_body_becomes_a_part_of_it() {
    let mut w = world();
    let car = cube(&mut w, "car", Vec3::Y * 6.0, 100.0);
    let arm = thing(&mut w, "arm", Vec3::ZERO, 0.0, None);
    let hand = cube(&mut w, "hand", Vec3::ZERO, 0.0);
    hang(&mut w, arm, car, Vec3::X);
    hang(&mut w, hand, arm, Vec3::X * 2.0);
    assert_eq!((w.phys.seat(hand), w.phys.seat(arm)), (Seat::With(car), Seat::Out));
    run(&mut w, 20);
    let (a, b) = (pos(&w, car), pos(&w, hand));
    assert!(a.y < 5.9 && (b - a).abs_diff_eq(Vec3::X * 3.0, 1e-3), "{a} {b}");
    assert_eq!(above(&w, 3.0), Some(hand));
    run(&mut w, 200);
    let still = pos(&w, car);
    assert!((still.y - 0.5).abs() < 0.05, "the car lies at {still}");
}
#[test]
fn a_body_below_a_parent_is_free_and_only_teleport_takes_it_along() {
    let mut w = world();
    let truck = thing(&mut w, "truck", Vec3::ZERO, 0.0, None);
    let cargo = cube(&mut w, "cargo", Vec3::ZERO, 20.0);
    hang(&mut w, cargo, truck, Vec3::new(2.0, 0.5, 0.0));
    run(&mut w, 60);
    let there = pos(&w, cargo);
    w.get_mut(truck).unwrap().pos = Vec3::X * 10.0;
    run(&mut w, 2);
    assert!(pos(&w, cargo).abs_diff_eq(there, 0.02), "it followed to {}", pos(&w, cargo));
    let turn = Quat::from_rotation_y(90f32.to_radians());
    w.get_mut(truck).unwrap().pos = Vec3::ZERO;
    run(&mut w, 1);
    w.teleport(truck, |e, below| {
        e.pos = below.unwrap_or(Vec3::X * 20.0);
        e.rot = if below.is_some() { e.rot } else { turn };
        e.prev = e.xform();
    });
    let now = pos(&w, cargo);
    assert!(now.abs_diff_eq(Vec3::new(20.0, there.y, -2.0), 0.03), "it stands at {now}");
    run(&mut w, 5);
    assert!(pos(&w, cargo).abs_diff_eq(now, 0.02) && above(&w, 20.0).is_none());
}
#[test]
fn a_joint_finds_both_bodies_by_their_paths() {
    let mut w = world();
    let car = cube(&mut w, "car", Vec3::Y * 4.0, 500.0);
    let hook = thing(&mut w, "car/hook", Vec3::ZERO, 0.0, None);
    let load = cube(&mut w, "load", Vec3::new(3.0, 4.0, 0.0), 10.0);
    hang(&mut w, hook, car, Vec3::X);
    w.phys.rules.gravity = Vec3::ZERO;
    let d = JointDesc { a: "car/hook".into(), b: "load".into(), at: Vec3::X * 0.5, ..Default::default() };
    let j = w.join(&d).unwrap();
    let ends = w.phys.joint_ends(j).unwrap();
    assert!(ends[0].abs_diff_eq(Vec3::new(1.5, 4.0, 0.0), 1e-4), "{ends:?}");
    w.phys.impulse(car, Vec3::Z * 2.0, Vec3::ZERO);
    run(&mut w, 60);
    let ends = w.phys.joint_ends(j).unwrap();
    let arm = pos(&w, load).distance(ends[0]);
    assert!(ends[0].z > 1.0 && ends[0].distance(ends[1]) < 0.05 && (arm - 1.5).abs() < 0.05, "{ends:?} {arm}");
    let same = JointDesc { a: "car".into(), b: "car/hook".into(), ..Default::default() };
    assert!(w.join(&same).unwrap_err().to_string().contains("one body"));
}
#[test]
fn switched_off_nothing_is_left_in_the_way_and_it_comes_back_at_rest() {
    let mut w = world();
    let car = cube(&mut w, "car", Vec3::Y * 8.0, 100.0);
    let hand = cube(&mut w, "hand", Vec3::ZERO, 0.0);
    hang(&mut w, hand, car, Vec3::X * 3.0);
    run(&mut w, 20);
    assert!(speed(&w, car).y < -1.0);
    w.activate(car, false).unwrap();
    assert_eq!((w.phys.seat(car), w.phys.seat(hand)), (Seat::Out, Seat::Out));
    let there = pos(&w, car);
    run(&mut w, 20);
    assert_eq!((pos(&w, car), above(&w, 0.0), above(&w, 3.0)), (there, None, None));
    w.activate(car, true).unwrap();
    assert_eq!((w.phys.seat(car), w.phys.seat(hand)), (Seat::Own, Seat::With(car)));
    assert_eq!(speed(&w, car), Vec3::ZERO);
    w.activate(hand, false).unwrap();
    run(&mut w, 1);
    assert_eq!((above(&w, 0.0), above(&w, 3.0)), (Some(car), None));
}
#[test]
fn a_body_without_a_collider_consists_of_what_hangs_below_it() {
    let mut w = world();
    let none = ColliderDesc { shape: "none".into(), ..Default::default() };
    let sign = thing(&mut w, "sign", Vec3::Y * 5.0, 30.0, Some(none));
    let (a, b) = (cube(&mut w, "a", Vec3::ZERO, 0.0), cube(&mut w, "b", Vec3::ZERO, 0.0));
    hang(&mut w, a, sign, Vec3::NEG_X);
    hang(&mut w, b, sign, Vec3::X);
    assert_eq!((w.phys.seat(a), w.phys.seat(b)), (Seat::With(sign), Seat::With(sign)));
    let mass = w.phys.motion(sign).unwrap().2;
    assert!((mass - 30.0).abs() < 1e-3, "it weighs {mass} kg");
    run(&mut w, 240);
    let (s, a) = (pos(&w, sign), pos(&w, a));
    assert!((s.y - 0.5).abs() < 0.05 && a.abs_diff_eq(s - Vec3::X, 0.02), "{s} {a}");
}
#[test]
fn without_its_collider_the_body_gives_its_shapes_back() {
    let mut w = world();
    let car = cube(&mut w, "car", Vec3::Y * 3.0, 100.0);
    let hand = cube(&mut w, "hand", Vec3::ZERO, 0.0);
    hang(&mut w, hand, car, Vec3::X * 3.0);
    w.collider(car, false).unwrap();
    assert_eq!((w.phys.seat(car), w.phys.seat(hand)), (Seat::Out, Seat::Own));
    w.collider(car, true).unwrap();
    assert_eq!((w.phys.seat(car), w.phys.seat(hand)), (Seat::Own, Seat::With(car)));
    w.hang_in_place(hand, None).unwrap();
    assert_eq!(w.phys.seat(hand), Seat::Own);
    run(&mut w, 30);
    assert!(pos(&w, car).y < 2.9 && pos(&w, hand).y == 3.0);
}
#[test]
fn only_what_moves_carries() {
    let mut w = world();
    let folder = thing(&mut w, "folder", Vec3::ZERO, 0.0, None);
    let wall = cube(&mut w, "wall", Vec3::ZERO, 0.0);
    hang(&mut w, wall, folder, Vec3::X * 5.0);
    assert!(!w.is_carried(wall) && !w.is_carried(folder));
    let car = cube(&mut w, "car", Vec3::Y * 3.0, 100.0);
    hang(&mut w, folder, car, Vec3::ZERO);
    assert!(w.is_carried(wall) && w.is_carried(folder) && !w.is_carried(car));
    w.let_go(folder);
    w.hang_on(wall, folder, None, Vec3::X, Vec3::ZERO).unwrap();
    assert!(w.is_carried(wall) && !w.is_carried(folder));
}
#[test]
fn a_mesh_below_a_body_says_what_to_do() {
    let mut w = world();
    let car = cube(&mut w, "car", Vec3::Y * 3.0, 100.0);
    let hand = cube(&mut w, "hand", Vec3::ZERO, 0.0);
    let shape = ColliderDesc { shape: "mesh".into(), ..Default::default() };
    w.get_mut(hand).unwrap().body.as_mut().unwrap().desc = std::sync::Arc::new(shape);
    let shelf = thing(&mut w, "shelf", Vec3::X * 5.0, 0.0, None);
    let nail = cube(&mut w, "nail", Vec3::ZERO, 0.0);
    hang(&mut w, hand, shelf, Vec3::Z);
    hang(&mut w, nail, shelf, Vec3::X);
    run(&mut w, 1);
    for id in [hand, shelf] {
        let link = w.tree.link(id);
        let e = w.hang_below(id, Some(car), Place::default(), AttachTo::Root).unwrap_err();
        let text = format!("{e:#}");
        assert!(text.contains("'hand'") && text.contains("give it a hull"), "{text}");
        assert_eq!((w.tree.parent(id), w.tree.link(id).local), (link.parent, link.local));
        assert_eq!((w.tree.children(shelf), w.tree.children(car)), (&[hand, nail][..], &[][..]));
    }
    assert_eq!((pos(&w, hand), pos(&w, shelf)), (Vec3::new(5.0, 0.0, 1.0), Vec3::X * 5.0));
    assert_eq!((w.phys.seat(hand), w.phys.seat(nail)), (Seat::Own, Seat::Own));
}
#[test]
fn a_body_that_cannot_carry_a_mesh_stays_off_as_a_whole() {
    let mut w = world();
    let car = cube(&mut w, "car", Vec3::Y * 3.0, 100.0);
    let (hand, foot) = (cube(&mut w, "hand", Vec3::ZERO, 0.0), cube(&mut w, "foot", Vec3::ZERO, 0.0));
    hang(&mut w, foot, car, Vec3::NEG_X * 3.0);
    hang(&mut w, hand, car, Vec3::X * 3.0);
    let shape = ColliderDesc { shape: "mesh".into(), ..Default::default() };
    let mesh = |w: &mut World| w.get_mut(hand).unwrap().body.as_mut().unwrap().desc = shape.clone().into();
    w.activate(car, false).unwrap();
    mesh(&mut w);
    assert!(w.activate(car, true).is_err() && !w.tree.is_active(car));
    assert_eq!([car, foot, hand].map(|id| w.phys.seat(id)), [Seat::Out; 3]);

    let mut w = world();
    let car = cube(&mut w, "car", Vec3::Y * 3.0, 100.0);
    let hand = cube(&mut w, "hand", Vec3::ZERO, 0.0);
    hang(&mut w, hand, car, Vec3::X * 3.0);
    w.collider(car, false).unwrap();
    w.get_mut(hand).unwrap().body.as_mut().unwrap().desc = shape.clone().into();
    assert!(w.collider(car, true).is_err() && !w.get(car).unwrap().body.as_ref().unwrap().on);
    assert_eq!((w.phys.seat(car), w.phys.seat(hand)), (Seat::Out, Seat::Own));
}
#[test]
fn a_touch_reaches_the_shape_and_the_body() {
    let touch = |a, b, bodies| Stir::Touch {
        a,
        b,
        bodies,
        kinds: Default::default(),
        pos: Vec3::ZERO,
        normal: Vec3::Y,
        speed: 1.0,
        impulse: 1.0,
    };
    assert_eq!(touch(5, 9, [4, 9]).heard_by(), [(5, 9), (4, 9), (9, 5)]);
    assert_eq!(touch(5, 9, [5, 8]).heard_by(), [(5, 9), (9, 5), (8, 5)]);
    let mut w = world();
    let car = cube(&mut w, "car", Vec3::Y * 2.0, 100.0);
    let foot = cube(&mut w, "foot", Vec3::ZERO, 0.0);
    let floor = thing(&mut w, "floor", Vec3::Y * 0.1, 0.0, Some(block([9.0, 0.1, 9.0])));
    hang(&mut w, foot, car, Vec3::NEG_Y * 0.8);
    let mut heard = vec![];
    for _ in 0..90 {
        run(&mut w, 1);
        for e in std::mem::take(&mut w.events) {
            if let crate::world::Event::Stir(s) = e {
                heard.extend(s.heard_by());
            }
        }
    }
    for pair in [(foot, floor), (car, floor), (floor, foot)] {
        assert!(heard.contains(&pair), "{pair:?} is missing in {heard:?}");
    }
}
#[test]
fn wheels_are_children_of_the_vehicle() {
    let mut w = world();
    let mut body = block([0.7, 0.3, 1.2]);
    body.offset = Vec3::Y * 0.3;
    let car = thing(&mut w, "car", Vec3::Y * 0.6, 300.0, Some(body));
    let mut wheels = vec![];
    for (x, z) in [(-0.8, -1.0), (0.8, -1.0), (-0.8, 1.0), (0.8, 1.0)] {
        let id = cube(&mut w, "", Vec3::ZERO, 0.0);
        hang(&mut w, id, car, Vec3::new(x, 0.0, z));
        wheels.push((id, WheelDesc { radius: 0.35, steer: z < 0.0, ..Default::default() }));
    }
    let first = wheels[0].0;
    w.vehicle_below(car, VehicleDesc::default(), &wheels).unwrap();
    assert_eq!(w.phys.seat(first), Seat::Out);
    run(&mut w, 90);
    w.yard.carts[0].pedals.drive = 1.0;
    run(&mut w, 120);
    let (at, wheel) = (pos(&w, car), pos(&w, first));
    assert!(at.z < -1.0, "the car stands at {at}");
    let place = w.get(car).unwrap().world_place();
    let local = Place::at(wheel).seen_from(place).pos;
    assert!((local.x + 0.8).abs() < 0.02 && (local.z + 1.0).abs() < 0.05, "the wheel is at {local}");
    w.activate(car, false).unwrap();
    run(&mut w, 30);
    assert!(pos(&w, car) == at && w.yard.carts.len() == 1);
    w.activate(car, true).unwrap();
    run(&mut w, 60);
    assert!(pos(&w, car).z < at.z - 0.2 && w.phys.seat(first) == Seat::Out);
    w.collider(car, false).unwrap();
    run(&mut w, 2);
    assert!(w.yard.carts.is_empty() && w.phys.is_loose(first), "the wheel does not roll away");
}

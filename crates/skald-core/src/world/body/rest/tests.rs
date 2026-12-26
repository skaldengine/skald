use super::super::seat::tests::{above, block, cube, hang, pos, run, speed, thing, world};
use crate::{
    phys::{Drive, Seat},
    scene::{ColliderDesc, JointDesc},
    world::World,
};
use glam::Vec3;

fn rope(w: &mut World, a: &str, b: &str, to: Vec3, length: f32) -> u32 {
    let (name, kind, to) = ("rope".to_string(), "rope".to_string(), Some(to));
    let ends = JointDesc { a: a.into(), b: b.into(), at: Vec3::Y * 0.5, to, ..Default::default() };
    w.join(&JointDesc { name, kind, length: Some(length), ..ends }).unwrap()
}
fn lamp_on_a_beam(w: &mut World) -> [u32; 2] {
    [cube(w, "beam", Vec3::Y * 6.0, 0.0), cube(w, "lamp", Vec3::Y * 3.0, 5.0)]
}

#[test]
fn a_rope_lets_go_while_its_beam_is_off_and_holds_again_as_long_as_it_was_set() {
    let mut w = world();
    let [beam, lamp] = lamp_on_a_beam(&mut w);
    let j = rope(&mut w, "lamp", "beam", Vec3::NEG_Y * 0.5, 2.0);
    run(&mut w, 30);
    assert!((pos(&w, lamp).y - 3.0).abs() < 0.05, "it hangs at {}", pos(&w, lamp));
    w.activate(beam, false).unwrap();
    assert!(w.phys.joint_ends(j).is_none() && w.phys.joint_length(j) == Some(2.0));
    assert!(w.phys.set_joint_length(j, 3.0));
    run(&mut w, 20);
    let low = pos(&w, lamp).y;
    assert!((2.1..2.7).contains(&low), "without the beam it is at {low}");
    w.activate(beam, true).unwrap();
    assert_eq!((w.phys.find_joint("rope"), w.phys.joint_length(j)), (Some(j), Some(3.0)));
    run(&mut w, 240);
    assert!((pos(&w, lamp).y - 2.0).abs() < 0.05, "it hangs at {}", pos(&w, lamp));
}
#[test]
fn a_joint_made_while_an_end_is_off_waits_for_it() {
    let mut w = world();
    let [beam, lamp] = lamp_on_a_beam(&mut w);
    w.activate(beam, false).unwrap();
    let j = rope(&mut w, "lamp", "beam", Vec3::NEG_Y * 0.5, 4.0);
    run(&mut w, 10);
    assert!(w.phys.joint(j).is_some() && w.phys.joint_ends(j).is_none());
    w.activate(beam, true).unwrap();
    run(&mut w, 240);
    assert!((pos(&w, lamp).y - 1.0).abs() < 0.05, "it hangs at {}", pos(&w, lamp));
}
#[test]
fn a_motor_in_a_folder_stops_with_it_and_turns_as_it_was_told_meanwhile() {
    let mut w = world();
    let folder = thing(&mut w, "folder", Vec3::ZERO, 0.0, None);
    let [frame, wheel] = [cube(&mut w, "frame", Vec3::ZERO, 0.0), cube(&mut w, "wheel", Vec3::ZERO, 10.0)];
    hang(&mut w, frame, folder, Vec3::Y * 5.0);
    hang(&mut w, wheel, folder, Vec3::new(1.5, 5.0, 0.0));
    let ends = JointDesc { a: "wheel".into(), b: "frame".into(), at: Vec3::NEG_X * 1.5, ..Default::default() };
    let motor = JointDesc { kind: "hinge".into(), axis: Vec3::X, speed: Some(180.0), damping: 500.0, ..ends };
    let j = w.join(&motor).unwrap();
    run(&mut w, 60);
    let spin = |w: &World| w.phys.motion(wheel).unwrap().1.x;
    let first = spin(&w);
    assert!((first.abs() - std::f32::consts::PI).abs() < 0.2, "it turns with {first}");
    w.activate(folder, false).unwrap();
    assert!(w.phys.drive(j, Drive { speed: Some(-2.0), damping: 500.0, ..Default::default() }));
    let there = w.get(wheel).unwrap().xform();
    run(&mut w, 30);
    assert_eq!(w.get(wheel).unwrap().xform(), there);
    w.activate(folder, true).unwrap();
    run(&mut w, 60);
    let now = spin(&w);
    assert!((now.abs() - 2.0).abs() < 0.2 && now * first < 0.0, "it turns with {now}, before {first}");
    assert!(pos(&w, wheel).abs_diff_eq(Vec3::new(1.5, 5.0, 0.0), 0.05), "it is at {}", pos(&w, wheel));
}
#[test]
fn a_joint_at_a_part_holds_the_body_again() {
    let mut w = world();
    w.phys.rules.gravity = Vec3::ZERO;
    let (car, hook) = (cube(&mut w, "car", Vec3::Y * 4.0, 500.0), cube(&mut w, "hook", Vec3::ZERO, 0.0));
    let load = cube(&mut w, "load", Vec3::new(5.0, 4.0, 0.0), 10.0);
    hang(&mut w, hook, car, Vec3::X * 3.0);
    w.activate(car, false).unwrap();
    let d = JointDesc { a: "load".into(), b: "hook".into(), at: Vec3::NEG_X * 2.0, ..Default::default() };
    let j = w.join(&d).unwrap();
    for _ in 0..2 {
        w.activate(car, true).unwrap();
        assert_eq!(w.phys.seat(hook), Seat::With(car));
        run(&mut w, 1);
        w.activate(car, false).unwrap();
    }
    w.activate(car, true).unwrap();
    w.phys.impulse(car, Vec3::Z * 4.0, Vec3::ZERO);
    run(&mut w, 60);
    let ends = w.phys.joint_ends(j).unwrap();
    assert!(ends[0].distance(ends[1]) < 0.05 && pos(&w, load).z > 0.5, "{ends:?}, the load is at {}", pos(&w, load));
}
#[test]
fn a_resting_joint_goes_with_what_it_held() {
    let mut w = world();
    let [beam, _] = lamp_on_a_beam(&mut w);
    let j = rope(&mut w, "lamp", "beam", Vec3::NEG_Y * 0.5, 2.0);
    w.activate(beam, false).unwrap();
    run(&mut w, 2);
    assert!(w.phys.joint(j).is_some());
    w.remove(beam);
    run(&mut w, 2);
    assert!(w.phys.joint(j).is_none());
}
#[test]
fn what_is_hung_below_something_that_is_off_keeps_its_joints() {
    let mut w = world();
    let [beam, lamp] = lamp_on_a_beam(&mut w);
    let j = rope(&mut w, "lamp", "beam", Vec3::NEG_Y * 0.5, 2.0);
    let folder = thing(&mut w, "folder", Vec3::ZERO, 0.0, None);
    w.activate(folder, false).unwrap();
    w.hang_in_place(beam, Some(folder)).unwrap();
    assert!(w.phys.joint(j).is_some() && w.phys.joint_ends(j).is_none());
    w.hang_in_place(beam, None).unwrap();
    run(&mut w, 120);
    assert!((pos(&w, lamp).y - 3.0).abs() < 0.05, "it hangs at {}", pos(&w, lamp));
}
#[test]
fn going_back_a_joint_rests_again() {
    let mut w = world();
    let [beam, lamp] = lamp_on_a_beam(&mut w);
    let j = rope(&mut w, "lamp", "beam", Vec3::NEG_Y * 0.5, 4.0);
    w.begin_round();
    w.activate(beam, false).unwrap();
    run(&mut w, 5);
    let (kept, there) = (w.keep(), pos(&w, lamp));
    let mut once = || {
        w.activate(beam, true).unwrap();
        run(&mut w, 90);
        let end = pos(&w, lamp);
        w.go_back(&kept);
        assert!(w.phys.joint(j).is_some() && w.phys.joint_ends(j).is_none() && !w.tree.is_active(beam));
        assert_eq!(pos(&w, lamp), there);
        end
    };
    let first = once();
    assert!((first.y - 1.0).abs() < 0.1, "it hangs at {first}");
    assert_eq!(once(), first);
}
#[test]
fn a_body_whose_only_shape_is_switched_off_hangs_on_its_rope_again() {
    let mut w = world();
    let none = ColliderDesc { shape: "none".into(), ..Default::default() };
    let sign = thing(&mut w, "sign", Vec3::Y * 5.0, 30.0, Some(none));
    let board = cube(&mut w, "board", Vec3::ZERO, 0.0);
    hang(&mut w, board, sign, Vec3::ZERO);
    let j = rope(&mut w, "sign", "", Vec3::Y * 8.0, 2.5);
    run(&mut w, 30);
    w.activate(board, false).unwrap();
    run(&mut w, 30);
    assert!(w.phys.joint(j).is_some() && !w.phys.is_loose(sign));
    w.activate(board, true).unwrap();
    run(&mut w, 60);
    assert!(w.phys.joint_ends(j).is_some());
    assert!((pos(&w, sign).y - 5.0).abs() < 0.05, "it hangs at {}", pos(&w, sign));
}
#[test]
fn a_belt_on_a_part_of_a_body_carries_what_lies_on_it() {
    let mut w = world();
    thing(&mut w, "floor", Vec3::NEG_Y * 0.1, 0.0, Some(block([20.0, 0.1, 20.0])));
    let truck = cube(&mut w, "truck", Vec3::Y * 0.5, 50000.0);
    let belt = ColliderDesc { belt: Some(Vec3::X * 1.5), ..block([6.0, 0.1, 0.5]) };
    let belt = thing(&mut w, "belt", Vec3::ZERO, 0.0, Some(belt));
    hang(&mut w, belt, truck, Vec3::Y * 0.6);
    let cargo = cube(&mut w, "cargo", Vec3::Y * 1.72, 5.0);
    run(&mut w, 90);
    let first = pos(&w, cargo);
    assert!((0.8..2.4).contains(&first.x) && above(&w, -3.0) == Some(belt), "the cargo is at {first}");
    let post = cube(&mut w, "post", Vec3::new(0.0, 0.5, 4.0), 0.0);
    let at = Vec3::Z * 2.0;
    w.join(&JointDesc { a: "truck".into(), b: "post".into(), at, ..Default::default() }).unwrap();
    run(&mut w, 60);
    let second = pos(&w, cargo);
    assert!(second.x - first.x > 0.8, "with a joint at the truck it only gets from {first} to {second}");
    w.activate(belt, false).unwrap();
    w.activate(belt, true).unwrap();
    run(&mut w, 60);
    let third = pos(&w, cargo);
    assert!(third.x - second.x > 0.8, "switched on again it only brings it from {second} to {third}");
    assert!(pos(&w, truck).length() < 0.6 && speed(&w, truck).length() < 0.05 && pos(&w, post).z == 4.0);
}

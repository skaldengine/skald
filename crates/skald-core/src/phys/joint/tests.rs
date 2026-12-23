//! Gelenke halten, reißen und erreichen ihr Ziel.
use super::*;
use crate::scene::ColliderDesc;
fn ball(p: &mut Phys, id: u32, at: Vec3, mass: f32) {
    let d = ColliderDesc { shape: "sphere".into(), size: vec![0.1], ..Default::default() };
    p.dynamic(id, &d, "", at, Quat::IDENTITY, Vec3::ONE, mass).unwrap();
}
fn hang(strength: f32, mass: f32) -> (Phys, u32, usize) {
    let mut p = Phys::default();
    ball(&mut p, 1, Vec3::ZERO, mass);
    let d = JointDesc { kind: "ball".into(), at: Vec3::Y, strength, ..Default::default() };
    let one = End { id: 1, bone: None };
    let j = p.join(&d, one, (Vec3::ZERO, Quat::IDENTITY), End::default(), (Vec3::ZERO, Quat::IDENTITY));
    let mut torn = 0;
    for _ in 0..120 {
        p.step(1.0 / 60.0, |_, _, _| {});
        torn += p.strain().len();
    }
    (p, j, torn)
}
#[test]
fn the_force_in_a_joint_is_the_weight_below_it() {
    let (p, j, torn) = hang(0.0, 10.0);
    let f = p.joint(j).unwrap().force;
    assert!((f - 98.1).abs() < 5.0 && torn == 0, "{f}");
}
#[test]
fn a_winch_pulls_its_load_up() {
    let mut p = Phys::default();
    let still = Quat::IDENTITY;
    ball(&mut p, 1, Vec3::ZERO, 10.0);
    let d = JointDesc { kind: "rope".into(), to: Some(Vec3::Y * 4.0), ..Default::default() };
    let j = p.join(&d, End { id: 1, bone: None }, (Vec3::ZERO, still), End::default(), (Vec3::ZERO, still));
    assert_eq!(p.joint_length(j), Some(4.0));
    for _ in 0..180 {
        let l = p.joint_length(j).unwrap();
        assert!(p.set_joint_length(j, (l - 1.0 / 60.0).max(1.5)));
        p.step(1.0 / 60.0, |_, _, _| {});
    }
    let up = p.joint_ends(j).unwrap()[0].y;
    assert!((up - 2.5).abs() < 0.1, "the load hangs at {up}");
}
#[test]
fn overloaded_joints_tear() {
    assert_eq!(hang(60.0, 10.0).2, 1);
    assert_eq!(hang(150.0, 10.0).2, 0);
}
#[test]
fn hinges_reach_their_target_and_keep_their_limit() {
    for (target, want) in [(40.0, 40.0f32), (120.0, 60.0)] {
        let mut p = Phys::default();
        p.rules.gravity = Vec3::ZERO;
        ball(&mut p, 1, Vec3::ZERO, 2.0);
        let d = JointDesc {
            kind: "hinge".into(),
            at: Vec3::X * 0.3,
            target: Some(target),
            limit: Some([-10.0, 60.0]),
            ..Default::default()
        };
        let o = (Vec3::ZERO, Quat::IDENTITY);
        let j = p.join(&d, End { id: 1, bone: None }, o, End::default(), o);
        for _ in 0..240 {
            p.step(1.0 / 60.0, |_, _, _| {});
        }
        let a = p.joint_at(j).unwrap().0.to_degrees();
        assert!((a - want).abs() < 1.5, "{a} instead of {want}");
    }
}

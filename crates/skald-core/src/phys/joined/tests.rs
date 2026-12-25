use super::*;

fn block(half: Vec3) -> ColliderDesc {
    ColliderDesc { shape: "box".into(), size: half.to_array().to_vec(), ..Default::default() }
}
fn join(p: &mut Phys, id: u32, host: u32, at: Vec3) {
    p.join_shape(id, host, &block(Vec3::splat(0.5)), "", (at, Quat::IDENTITY), Vec3::ONE, None).unwrap();
}
fn floating() -> Phys {
    let mut p = Phys::default();
    p.rules.gravity = Vec3::ZERO;
    p
}
fn down(p: &mut Phys, x: f32) -> Option<u32> {
    p.step(1.0 / 60.0, |_, _, _| {});
    p.ray(Vec3::new(x, 9.0, 0.0), Vec3::NEG_Y, 20.0, None).map(|h| h.entity)
}
fn host(p: &mut Phys, d: &ColliderDesc) {
    p.dynamic(1, d, "", Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, 10.0).unwrap();
}

#[test]
fn a_joined_shape_moves_with_the_body_and_keeps_its_own_number() {
    let mut p = floating();
    host(&mut p, &block(Vec3::splat(0.5)));
    join(&mut p, 2, 1, Vec3::X * 3.0);
    assert_eq!((p.seat(1), p.seat(2), p.core(2), p.core(1)), (Seat::Own, Seat::With(1), 1, 1));
    assert_eq!((down(&mut p, 3.0), down(&mut p, 0.0)), (Some(2), Some(1)));
    p.put(1, Vec3::X * 2.0, Quat::IDENTITY, false);
    assert_eq!((down(&mut p, 5.0), down(&mut p, 3.4)), (Some(2), None));
}
#[test]
fn the_weight_stays_with_the_collider_of_the_body() {
    let mut p = floating();
    host(&mut p, &block(Vec3::splat(0.5)));
    join(&mut p, 2, 1, Vec3::X * 3.0);
    p.impulse(2, Vec3::Z, Vec3::ZERO);
    let (vel, spin, mass, _) = p.motion(1).unwrap();
    assert!((mass - 10.0).abs() < 1e-3 && spin == Vec3::ZERO && vel.abs_diff_eq(Vec3::Z, 1e-5), "{vel} {mass}");
    let center = p.w.bodies[p.bodies[&1]].local_center_of_mass();
    assert!(g(center).length() < 1e-5, "{center:?}");
}
#[test]
fn a_body_without_a_collider_spreads_its_weight_over_the_shapes_below() {
    let mut p = floating();
    let none = ColliderDesc { shape: "none".into(), ..Default::default() };
    p.bare(1, &none, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, 12.0).unwrap();
    join(&mut p, 2, 1, Vec3::X);
    join(&mut p, 3, 1, Vec3::X * 3.0);
    let middle = |p: &Phys| {
        let b = &p.w.bodies[p.bodies[&1]];
        (b.mass(), g(b.local_center_of_mass()).x)
    };
    let (mass, x) = middle(&p);
    assert!((mass - 12.0).abs() < 1e-3 && (x - 2.0).abs() < 1e-4, "{mass} {x}");
    p.clear(3);
    let (mass, x) = middle(&p);
    assert!((mass - 12.0).abs() < 1e-3 && (x - 1.0).abs() < 1e-4, "{mass} {x}");
    p.clear(2);
    assert!(!p.is_loose(1) && p.seat(1) == Seat::Out, "a body without any shape is still there");
}
#[test]
fn a_mesh_cannot_join_a_body() {
    let mut p = floating();
    host(&mut p, &block(Vec3::splat(0.5)));
    let d = ColliderDesc { shape: "mesh".into(), ..Default::default() };
    let done = p.join_shape(2, 1, &d, "wall", (Vec3::ZERO, Quat::IDENTITY), Vec3::ONE, None);
    assert!(done.unwrap_err().to_string().contains("give it a hull"));
}
#[test]
fn a_joined_shape_can_move_and_grow() {
    let mut p = floating();
    host(&mut p, &block(Vec3::splat(0.5)));
    join(&mut p, 2, 1, Vec3::X * 3.0);
    let d = block(Vec3::splat(0.5));
    p.fit_shape(2, &d, "", (Vec3::X * 6.0, Quat::IDENTITY), Vec3::ONE, true);
    assert_eq!((down(&mut p, 3.0), down(&mut p, 6.0), down(&mut p, 7.5)), (None, Some(2), None));
    p.fit_shape(2, &d, "", (Vec3::X * 6.0, Quat::IDENTITY), Vec3::splat(4.0), false);
    assert_eq!(down(&mut p, 7.5), Some(2));
}
#[test]
fn removing_the_body_removes_what_was_joined() {
    let mut p = floating();
    host(&mut p, &block(Vec3::splat(0.5)));
    join(&mut p, 2, 1, Vec3::X * 3.0);
    p.clear(1);
    assert_eq!((p.seat(2), down(&mut p, 3.0)), (Seat::Out, None));
}
#[test]
fn going_back_brings_joined_shapes_back() {
    let mut p = floating();
    host(&mut p, &block(Vec3::splat(0.5)));
    join(&mut p, 2, 1, Vec3::X * 3.0);
    down(&mut p, 0.0);
    let kept = p.keep();
    p.clear(2);
    assert_eq!(down(&mut p, 3.0), None);
    p.go_back(&kept);
    assert_eq!((p.seat(2), down(&mut p, 3.0)), (Seat::With(1), Some(2)));
}

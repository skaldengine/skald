//! Prüfungen: Was schwimmt, wie tief es liegt, und ob ein Boot aufrecht bleibt und dem Ruder folgt.
use super::*;
use crate::basin::{Reach, Surface};

const DT: f32 = 1.0 / 60.0;

/// Ruhiges oder ziehendes Wasser, Spiegel auf 0
fn drift(p: &mut Phys, seconds: f32, flow: Vec3) {
    let (mut out, mut reach) = (Wake::default(), Reach::everywhere());
    for _ in 0..(seconds / DT) as usize {
        p.float(DT, &mut reach, &|_| Some(Surface { y: 0.0, depth: 50.0, flow, normal: Vec3::Y }), &mut out);
        p.step(DT, |_, _, _| {});
    }
}
fn crate_of(mass: f32) -> Phys {
    let mut p = Phys::default();
    let d = ColliderDesc { shape: "box".into(), size: vec![0.5, 0.5, 0.5], offset: Vec3::ZERO, ..Default::default() };
    p.dynamic(1, &d, "", Vec3::new(0.0, 1.0, 0.0), Quat::from_rotation_x(0.2), Vec3::ONE, mass).unwrap();
    p
}
fn place(p: &Phys) -> (Vec3, Quat) {
    let b = p.w.bodies.get(p.bodies[&1]).unwrap();
    let r = b.rotation();
    (g(b.translation()), Quat::from_xyzw(r.x, r.y, r.z, r.w))
}
#[test]
fn a_crate_lies_as_deep_as_it_is_heavy() {
    let mut p = crate_of(600.0);
    drift(&mut p, 20.0, Vec3::ZERO);
    // Tauchtiefe 0,6 m, also liegt die Mitte 0,1 m unter dem Spiegel
    let y = place(&p).0.y;
    assert!((y + 0.1).abs() < 0.06, "{y}");
    let mut p = crate_of(1500.0);
    drift(&mut p, 5.0, Vec3::ZERO);
    assert!(place(&p).0.y < -3.0);
}
#[test]
fn current_takes_a_crate_along() {
    let mut p = crate_of(400.0);
    drift(&mut p, 10.0, Vec3::X);
    let v = p.velocity(1).unwrap().0;
    assert!((v.x - 1.0).abs() < 0.1, "{v}");
}
#[test]
fn a_boat_stays_upright_under_a_passenger_and_follows_its_rudder() {
    let mut p = Phys::default();
    let d = BoatDesc { size: [5.2, 1.75, 0.8], mass: 380.0, ..Default::default() };
    p.launch(1, &d, Vec3::Y * 0.2, Quat::IDENTITY, 1.0).unwrap();
    // Jemand steht einen halben Meter neben der Mitte
    for _ in 0..600 {
        let (at, q) = place(&p);
        p.load(1, at + q * Vec3::X * 0.5, Vec3::NEG_Y * (80.0 * 9.81 * DT));
        drift(&mut p, DT * 1.5, Vec3::ZERO);
    }
    let (at, q) = place(&p);
    let up = (q * Vec3::Y).y;
    assert!(up > 0.94 && at.y.abs() < 0.4, "{up} {at}");
    p.helm(1).unwrap().power = 1.0;
    drift(&mut p, 8.0, Vec3::ZERO);
    let v = p.velocity(1).unwrap().0;
    assert!(v.z < -2.6 && v.x.abs() < 0.3, "{v}");
    p.helm(1).unwrap().rudder = 1.0;
    drift(&mut p, 1.5, Vec3::ZERO);
    let fore = place(&p).1 * Vec3::NEG_Z;
    assert!(fore.x > 0.3 && fore.y.abs() < 0.3, "{fore}");
}
#[test]
fn a_storm_drives_a_boat_and_a_breeze_does_not() {
    let run = |wind: Vec3, share: f32| {
        let mut p = Phys::default();
        let d = BoatDesc { size: [5.2, 1.75, 0.8], mass: 380.0, wind: share, ..Default::default() };
        p.launch(1, &d, Vec3::ZERO, Quat::IDENTITY, 1.0).unwrap();
        drift(&mut p, 3.0, Vec3::ZERO);
        let from = place(&p).0;
        for _ in 0..600 {
            p.blow_boats(DT, &|_| wind);
            drift(&mut p, DT * 1.5, Vec3::ZERO);
        }
        let (at, q) = place(&p);
        assert!((q * Vec3::Y).y > 0.94, "it turned over");
        (at - from).with_y(0.0)
    };
    // Der übliche Wind einer Szene ohne Wetter
    assert!(run(Vec3::new(1.6, 0.0, 0.7), 1.0).length() < 0.05);
    let (gone, calm) = (run(Vec3::NEG_Z * 14.0, 1.0), run(Vec3::NEG_Z * 14.0, 0.0));
    assert!(gone.z < -1.0 && gone.z > -100.0 && calm.length() < 0.05, "{gone} {calm}");
}
#[test]
fn a_fast_hull_lifts_itself_out_and_skims() {
    let run = |skim: f32| {
        let mut p = Phys::default();
        let d = BoatDesc { size: [6.0, 2.0, 1.0], mass: 900.0, speed: 20.0, accel: 5.0, skim, ..Default::default() };
        p.launch(1, &d, Vec3::ZERO, Quat::IDENTITY, 1.0).unwrap();
        drift(&mut p, 3.0, Vec3::ZERO);
        p.helm(1).unwrap().power = 1.0;
        drift(&mut p, 25.0, Vec3::ZERO);
        let (at, q) = place(&p);
        assert!((q * Vec3::Y).y > 0.9, "skim {skim}: it turned over");
        (-p.velocity(1).unwrap().0.z, at.y)
    };
    let (slow, deep) = run(0.0);
    let (fast, high) = run(1.0);
    assert!(fast > 15.0 && fast > slow + 3.0, "{slow} without, {fast} with");
    assert!(high > deep + 0.03, "{deep} without, {high} with");
}

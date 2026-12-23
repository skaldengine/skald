use super::keys::{Keys, Lay, pack};
use super::show::Play;
use glam::{Quat, Vec3};

fn at(x: f32) -> Lay {
    Lay { pos: Vec3::X * x, rot: Quat::IDENTITY, scale: Vec3::ONE, visible: true }
}
#[test]
fn a_thing_that_lay_still_starts_late() {
    let mut k = Keys::default();
    k.add(0.0, at(0.0));
    k.add(1.0, at(0.0));
    k.add(2.0, at(1.0));
    let x = |t: f32| k.at(t).unwrap().pos.x;
    assert_eq!((x(-1.0), x(1.0), x(1.9)), (0.0, 0.0, 0.0));
    assert!(x(1.99) > 0.5 && x(5.0) == 1.0);
}
#[test]
fn forgets_what_no_longer_counts() {
    let mut k = Keys::default();
    (0..10).for_each(|i| k.add(i as f32, at(i as f32)));
    k.forget(5.5);
    assert!(k.at(5.5).is_some_and(|l| l.pos.x >= 5.0));
    assert_eq!(k.at(0.0).unwrap().pos.x, 5.0);
}
#[test]
fn bones_survive_packing_and_mixing() {
    let bone = |deg: f32, x: f32| {
        let (q, t) = (Quat::from_rotation_y(deg.to_radians()), Vec3::new(x, 1.0, -x));
        let d = Quat::from_xyzw(t.x, t.y, t.z, 0.0) * q * 0.5;
        ([q.into(), d.into(), [1.1, 0.0, 0.0, 0.0]], t)
    };
    // Wo ein dualer Quaternion hinschiebt
    let place = |m: [[f32; 4]; 3]| 2.0 * (Quat::from_array(m[1]) * Quat::from_array(m[0]).conjugate()).xyz();
    let ((a, ta), (b, tb)) = (bone(10.0, 20.0), bone(30.0, 20.4));
    let (pa, mut pb) = (pack(&[a])[0], pack(&[b])[0]);
    assert!(place(pa.rows()).distance(ta) < 2e-3);
    let mid = |b| pa.mix(&b, 0.5).rows();
    assert!(place(mid(pb)).distance((ta + tb) * 0.5) < 0.05);
    // Dieselbe Drehung mit umgekehrtem Vorzeichen
    pb = pack(&[[b[0].map(|x| -x), b[1].map(|x| -x), b[2]]])[0];
    assert!(place(mid(pb)).distance((ta + tb) * 0.5) < 0.05);
}
#[test]
fn slow_motion() {
    let mut p = Play::new(10.0, 1.0, vec![[0.0, 1.0], [0.5, 0.2]], vec![]);
    let mut n = 0;
    while p.turn(99.0, 0.01) {
        n += 1;
    }
    // 0,5 s werden immer langsamer, danach geht der Rest mit 0,2
    assert!((390..410).contains(&n), "{n}");
}

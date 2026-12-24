//! Seile ohne Welt: Länge, Ruhe, und wer an ihnen hängt.
use super::*;
use crate::phys::Phys;
#[test]
fn ropes_keep_their_length_and_fall_asleep() {
    let p = Phys::default();
    let feel = Touch { phys: &p, height: None, own: 0 };
    let at = Vec3::Y * 8.0;
    let mut c = Cord::new(RopeDesc { length: 5.0, ..Default::default() }, at, 0.0);
    c.v.iter_mut().enumerate().for_each(|(i, v)| *v = Vec3::X * i as f32 * 0.2);
    let long = |c: &Cord| c.p.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
    let mut far = 0.0f32;
    for _ in 0..240 {
        c.step(at, Vec3::ZERO, 1.0 / 60.0, &feel);
        assert!(long(&c) < 5.12, "{}", long(&c));
        far = far.max(c.p.last().unwrap().x);
    }
    assert!(far > 1.0);
    let load = Load { who: 1, s: 3.0, hand: Vec3::new(1.0, 5.2, 0.0), foot: None, throw: None };
    c.hang(load);
    for _ in 0..60 {
        c.step(at, Vec3::ZERO, 1.0 / 60.0, &feel);
    }
    assert!(c.at(3.0).distance(load.hand) < 0.12 && c.at(1.5).distance(at.lerp(load.hand, 0.5)) < 0.01);
    assert!((c.nearest(load.hand).1 - 3.0).abs() < 0.15);
    c.on.clear();
    for _ in 0..5000 {
        c.step(at, Vec3::ZERO, 1.0 / 60.0, &feel);
    }
    assert!(c.asleep() && c.p.last().unwrap().distance(Vec3::Y * 3.0) < 0.05);
}
#[test]
fn a_rope_is_straight_from_one_climber_to_the_next() {
    let p = Phys::default();
    let feel = Touch { phys: &p, height: None, own: 0 };
    let at = Vec3::Y * 9.0;
    let mut c = Cord::new(RopeDesc { length: 8.0, ..Default::default() }, at, 0.0);
    let (a, b) = (Vec3::new(1.2, 7.4, 0.0), Vec3::new(1.2, 5.4, 0.0));
    // Der untere kam zuerst
    c.hang(Load { who: 2, s: 4.0, hand: b, foot: None, throw: None });
    c.hang(Load { who: 1, s: 2.0, hand: a, foot: Some(a - Vec3::Y * 1.36), throw: None });
    for _ in 0..30 {
        c.step(at, Vec3::ZERO, 1.0 / 60.0, &feel);
    }
    assert!(c.at(2.0).distance(a) < 0.12 && c.at(4.0).distance(b) < 0.12, "{:?}", c.p);
    assert!(c.at(1.0).distance(at.lerp(a, 0.5)) < 0.01 && c.at(3.0).distance(a.lerp(b, 0.5)) < 0.01);
    let who = |b: [Option<Load>; 2]| b.map(|l| l.map(|l| l.who));
    assert_eq!(who(c.beside(1, 2.0)), [None, Some(2)]);
    assert_eq!(who(c.beside(2, 4.0)), [Some(1), None]);
    // Gleich hoch: nie beide über oder beide unter dem anderen
    assert_eq!(who(c.beside(1, 4.0)), [None, Some(2)]);
}
#[test]
fn a_rope_nobody_sees_swings_out_and_follows_its_beginning() {
    let p = Phys::default();
    let feel = Touch { phys: &p, height: None, own: 0 };
    let (at, dt) = (Vec3::Y * 8.0, 1.0 / 60.0);
    let mut c = Cord::new(RopeDesc { length: 5.0, ..Default::default() }, at, 0.0);
    c.hang(Load { who: 1, s: 4.0, hand: Vec3::new(3.0, 5.4, 0.0), foot: None, throw: None });
    c.step(at, Vec3::ZERO, dt, &feel);
    c.on.clear();
    assert!(c.p.last().unwrap().x > 0.1);
    for _ in 0..5000 {
        c.far(at, dt, &feel);
    }
    assert!(c.p.last().unwrap().distance(Vec3::Y * 3.0) < 0.05, "{:?}", c.p.last());
    c.far(at + Vec3::X, dt, &feel);
    assert!(c.p.last().unwrap().distance(Vec3::new(1.0, 3.0, 0.0)) < 0.05 && !c.used);
}

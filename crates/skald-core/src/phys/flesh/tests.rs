//! Kissen geben nach, Blech behält Beulen, beides auf jedem Lauf gleich.
use super::*;
use crate::{phys::tests::boxed, scene::ColliderDesc};
/// Würfel mit halber Kante `r`, jede Seite in 3 × 3 Felder geteilt
fn cube(r: f32, at: Vec3) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (mut p, mut t): (Vec<Vec3>, Vec<[u32; 3]>) = (vec![], vec![]);
    for k in 0..6 {
        let n = Vec3::AXES[k / 2] * if k % 2 == 0 { 1.0 } else { -1.0 };
        let u = Vec3::AXES[(k / 2 + 1) % 3];
        let w = n.cross(u);
        let mut dot = |a: usize, b: usize| {
            let x = n + u * (a as f32 / 1.5 - 1.0) + w * (b as f32 / 1.5 - 1.0);
            let x = at + x * r;
            p.iter().position(|q| q.distance(x) < 1e-4).unwrap_or_else(|| {
                p.push(x);
                p.len() - 1
            }) as u32
        };
        for (a, b) in (0..9).map(|i| (i % 3, i / 3)) {
            let c = [dot(a, b), dot(a + 1, b), dot(a + 1, b + 1), dot(a, b + 1)];
            t.extend([[c[0], c[1], c[2]], [c[0], c[2], c[3]]]);
        }
    }
    (p, t)
}
fn soft(p: &mut Phys, id: u32, at: Vec3, firm: f32, dent: f32) {
    let (points, tris) = cube(0.3, at);
    let d = FleshDesc {
        id,
        points: &points,
        tris: &tris,
        cell: 0.2,
        density: 120.0,
        firm,
        dent,
        damping: 1.0,
        friction: 0.8,
        kind: 0,
    };
    p.add_flesh(&d).unwrap();
}
fn span(p: &Phys, id: u32) -> (f32, f32) {
    let f = &p.flesh[&id];
    let b = p.w.soft_bodies.get(f.body).unwrap();
    let y = f.seats.iter().map(|(c, w)| (0..4).map(|k| b.particle_position(c[k] as usize).y * w[k]).sum::<f32>());
    y.fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)))
}
fn run(p: &mut Phys, n: usize) {
    (0..n).for_each(|_| p.step(1.0 / 60.0, |_, _, _| {}));
}
#[test]
fn a_cushion_gives_way_under_a_stone_and_springs_back() {
    let mut p = Phys::default();
    boxed(&mut p, 1, Vec3::NEG_Y, Vec3::new(20.0, 1.0, 20.0));
    soft(&mut p, 2, Vec3::Y * 0.32, 2.0e4, 0.0);
    run(&mut p, 120);
    let (lo, hi) = span(&p, 2);
    assert!((-0.03..0.05).contains(&lo) && (0.5..0.66).contains(&hi), "it stands from {lo} to {hi}");
    let d = ColliderDesc { shape: "box".into(), size: vec![0.35, 0.1, 0.35], ..Default::default() };
    p.dynamic(3, &d, "", Vec3::Y * 0.9, Quat::IDENTITY, Vec3::ONE, 120.0).unwrap();
    run(&mut p, 180);
    let pressed = span(&p, 2).1;
    assert!(pressed < hi - 0.03 && pressed > 0.15, "under the stone it is {pressed} m high, before {hi}");
    p.remove(3);
    run(&mut p, 180);
    let back = span(&p, 2).1;
    assert!((back - hi).abs() < 0.03, "it stays {back} m high");
}
#[test]
fn a_cushion_can_be_pumped_up_and_let_out() {
    let mut p = Phys::default();
    boxed(&mut p, 1, Vec3::NEG_Y, Vec3::new(20.0, 1.0, 20.0));
    soft(&mut p, 2, Vec3::Y * 0.32, 2.0e4, 0.0);
    let mut high = |firm: Option<f32>, air: Option<f32>| {
        assert!(p.firm_flesh(2, firm, air));
        run(&mut p, 240);
        span(&p, 2).1
    };
    let normal = high(None, None);
    let full = high(None, Some(1.4));
    let flat = high(None, Some(0.6));
    assert!(full > normal + 0.02 && flat < normal - 0.03, "{normal} m, pumped up {full}, let out {flat}");
    let slump = high(Some(2.0e3), Some(1.0));
    assert!(slump < normal - 0.01, "as jelly it stands {slump} m high, before {normal}");
}
#[test]
fn tin_keeps_its_dent_and_the_same_run_gives_the_same_bits() {
    let once = || {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::NEG_Y, Vec3::new(20.0, 1.0, 20.0));
        soft(&mut p, 2, Vec3::Y * 0.32, 6.0e4, 0.02);
        run(&mut p, 60);
        let hi = span(&p, 2).1;
        let d = ColliderDesc { shape: "sphere".into(), size: vec![0.15], ..Default::default() };
        p.dynamic(3, &d, "", Vec3::Y * 2.5, Quat::IDENTITY, Vec3::ONE, 60.0).unwrap();
        run(&mut p, 60);
        p.remove(3);
        run(&mut p, 120);
        let b = p.w.soft_bodies.get(p.flesh[&2].body).unwrap();
        let all: Vec<_> = b.particle_positions().map(|x| [x.x, x.y, x.z].map(f32::to_bits)).collect();
        (hi, all, p)
    };
    let (_, a, p) = once();
    assert!(a == once().1);
    // Oben in der Mitte liegt sie jetzt tiefer als am Rand
    let (points, _) = p.flesh_at(2).unwrap_or_else(|| {
        let mut p = p;
        p.shove_flesh(2, |_| Vec3::Y * 1e-4);
        p.flesh_at(2).unwrap()
    });
    let top: Vec<Vec3> = points.into_iter().filter(|x| x.y > 0.3).collect();
    let mid = top.iter().filter(|x| x.x.hypot(x.z) < 0.16).map(|x| x.y).fold(f32::MAX, f32::min);
    let rim = top.iter().filter(|x| x.x.hypot(x.z) > 0.35).map(|x| x.y).fold(f32::MIN, f32::max);
    assert!(rim - mid > 0.01, "rim {rim}, middle {mid}");
}
#[test]
fn a_soft_body_that_rests_stays_in_the_air_and_falls_from_there() {
    let mut p = Phys::default();
    soft(&mut p, 2, Vec3::Y * 4.0, 2.0e4, 0.0);
    run(&mut p, 10);
    let there = span(&p, 2);
    p.rest_flesh(2, true);
    p.shove_flesh(2, |_| Vec3::Y * 9.0);
    run(&mut p, 60);
    assert_eq!(span(&p, 2), there);
    p.rest_flesh(2, false);
    run(&mut p, 1);
    assert!((span(&p, 2).0 - there.0).abs() < 0.02, "it jumps from {there:?} to {:?}", span(&p, 2));
    run(&mut p, 30);
    let fell = there.0 - span(&p, 2).0;
    assert!((0.8..1.8).contains(&fell), "it fell {fell} m");
}
#[test]
fn a_soft_body_waits_where_its_stone_was_and_hangs_on_it_again() {
    let mut p = Phys::default();
    p.rules.gravity = Vec3::ZERO;
    soft(&mut p, 2, Vec3::Y * 4.0, 2.0e4, 0.0);
    let d = ColliderDesc { shape: "box".into(), size: vec![0.3, 0.1, 0.3], ..Default::default() };
    let stone = |p: &mut Phys| p.dynamic(3, &d, "", Vec3::Y * 4.5, Quat::IDENTITY, Vec3::ONE, 50.0).unwrap();
    stone(&mut p);
    let (points, _) = cube(0.3, Vec3::Y * 4.0);
    let top: Vec<u32> = (0..points.len() as u32).filter(|k| points[*k as usize].y > 4.29).collect();
    p.stitch_flesh(2, &top, End { id: 3, bone: None }, (Vec3::Y * 4.5, Quat::IDENTITY), 0);
    let held = |p: &Phys| p.flesh[&2].stitches.iter().filter(|s| s.both).count();
    let all = held(&p);
    assert!(all > 0);
    p.pin_flesh(|id| id == 3);
    p.clear(3);
    p.rules.gravity = Vec3::NEG_Y * 9.81;
    p.grip_flesh(|_| true);
    run(&mut p, 60);
    assert!(held(&p) == 0 && span(&p, 2).1 > 4.2, "it does not wait: {:?}", span(&p, 2));
    stone(&mut p);
    p.grip_flesh(|_| true);
    assert_eq!(held(&p), all);
    run(&mut p, 60);
    let (soft, hard) = (span(&p, 2).1, p.w.bodies[p.bodies[&3]].translation().y);
    assert!(hard < 2.0 && (hard - soft - 0.2).abs() < 0.15, "the stone is at {hard}, the cushion ends at {soft}");
    p.pin_flesh(|id| id == 3);
    p.grip_flesh(|_| false);
    assert!(p.flesh[&2].stitches.is_empty());
}

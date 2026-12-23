use super::*;
use skald_asset::weave::{FabricDesc, Knot};

/// Tuch in der xy-Ebene mit `n` × `n` Punkten
fn sheet(n: u32, size: f32, d: FabricDesc) -> Arc<Weave> {
    let mut w = Weave { desc: d, ..Default::default() };
    for y in 0..n {
        for x in 0..n {
            let pos = [x as f32 * size / (n - 1) as f32, y as f32 * size / (n - 1) as f32, 0.0];
            w.knots.push(Knot { pos, ..Default::default() });
        }
    }
    for y in 0..n - 1 {
        for x in 0..n - 1 {
            let i = y * n + x;
            w.tris.extend([[i, i + 1, i + n + 1], [i, i + n + 1, i + n]]);
        }
    }
    Arc::new(w)
}
fn hung(d: FabricDesc) -> Cloth {
    let w = sheet(13, 1.2, d);
    let top = knots(&PinDesc { edge: "top".into(), radius: 0.01, ..Default::default() }, &w);
    assert_eq!(top.len(), 13);
    let mut c = Cloth::new(w.clone(), 1.0, |p| p);
    c.pin(top.into_iter().map(|knot| Pin { knot, to: Hold::World, at: w.at(knot as usize), group: 0 }));
    c
}
fn run(c: &mut Cloth, frames: usize, wind: Vec3, limbs: &[Limb]) {
    for i in 0..frames {
        let a = Air { dt: 1.0 / 60.0, time: i as f32 / 60.0, gravity: Vec3::Y * -9.81, wind, limbs, walls: &[] };
        c.step(&a);
    }
}
#[test]
fn a_banner_hangs_without_stretching_and_wind_lifts_it() {
    let mut c = hung(Default::default());
    run(&mut c, 240, Vec3::ZERO, &[]);
    let (lo, hi) = c.bounds();
    assert!((hi.y - lo.y - 1.2).abs() < 0.03, "length {}", hi.y - lo.y);
    run(&mut c, 240, Vec3::Z * 9.0, &[]);
    let low = c.p[6];
    assert!(low.z > 0.35, "the wind does not lift it: {low}");
    assert!(c.p.iter().all(|p| p.is_finite()));
}
#[test]
fn cloth_stays_outside_of_bodies() {
    let mut c = hung(Default::default());
    let at = |x: f32| [Vec3::new(x, 0.5, 0.15), Vec3::new(x, 0.5, 0.15)];
    let l = [Limb { a: at(-1.0), b: at(2.0), r: 0.25 }];
    run(&mut c, 200, Vec3::ZERO, &l);
    for (k, p) in c.p.iter().enumerate().filter(|(k, _)| c.w[*k] > 0.0) {
        let d = Vec3::new(0.0, p.y - 0.5, p.z - 0.15).length();
        assert!(d > 0.24, "point {k} is {d} m from the axis");
    }
}
#[test]
fn a_slash_tears_it_and_the_lower_half_falls() {
    let mut c = hung(Default::default());
    run(&mut c, 30, Vec3::ZERO, &[]);
    assert!(c.slash(Vec3::new(-1.0, 0.6, 0.0), Vec3::new(3.0, 0.6, 0.0), 0.06) > 10);
    run(&mut c, 60, Vec3::ZERO, &[]);
    assert!(c.p[6].y < -2.0, "{}", c.p[6]);
    assert!(c.p[13 * 11 + 6].y > 0.9);
    assert_eq!(c.unpin(|_| true), 13);
    run(&mut c, 60, Vec3::ZERO, &[]);
    assert!(c.p[13 * 11 + 6].y < -2.0);
}
#[test]
fn strong_wind_rips_weak_cloth() {
    let mut c = hung(FabricDesc { tear: 0.1, stretch: 1.0, ..Default::default() });
    run(&mut c, 30, Vec3::ZERO, &[]);
    assert!(c.rips.is_empty());
    c.shove(Vec3::new(0.6, 0.3, 0.0), 0.4, |_| Vec3::Z * 90.0);
    run(&mut c, 30, Vec3::ZERO, &[]);
    assert!(!c.rips.is_empty());
}

use super::*;
use crate::desc::{SplineDesc, SplineKind};

fn road(rows: &str) -> SplineDesc {
    SplineDesc { name: "r".into(), kind: SplineKind::Road, rows: rows.into(), ..Default::default() }
}
/// Kreis mit 100 m Radius, im Uhrzeigersinn von oben gesehen (nach rechts)
fn ring(d: &mut SplineDesc) {
    d.closed = true;
    d.rows = (0..12)
        .map(|k| {
            let a = k as f32 * std::f32::consts::TAU / 12.0;
            format!("{} {}\n", a.cos() * 100.0, a.sin() * 100.0)
        })
        .collect();
}
#[test]
fn a_straight_road_knows_its_place() {
    let w = Way::new(&road("0 0\n0 -100"), |_, _| 3.0).unwrap();
    assert!((w.length() - 100.0).abs() < 1e-3);
    let p = w.at(40.0);
    assert!((p.pos - Vec3::new(0.0, 3.0, -40.0)).length() < 1e-3, "{:?}", p.pos);
    assert!((p.right - Vec3::X).length() < 1e-4 && (p.up - Vec3::Y).length() < 1e-4 && p.curve.abs() < 1e-5);
    let n = w.nearest(Vec2::new(2.0, -30.2));
    assert!((n.s - 30.2).abs() < 1e-3 && (n.side - 2.0).abs() < 1e-4, "{n:?}");
    // Hinter dem Ende
    let n = w.nearest(Vec2::new(-3.0, -104.0));
    assert!((n.s - 100.0).abs() < 1e-3 && (n.side + 3.0).abs() < 1e-3 && (n.away - 5.0).abs() < 1e-3);
    assert!(w.within(Vec2::new(9.0, -50.0), 8.0).is_none() && w.within(Vec2::new(9.0, -50.0), 10.0).is_some());
}
#[test]
fn a_ring_bends_leans_and_closes() {
    let mut d = road("");
    ring(&mut d);
    (d.camber, d.speed) = (12.0, 90.0);
    let w = Way::new(&d, |_, _| 0.0).unwrap();
    assert!((w.length() - 628.0).abs() < 4.0, "{}", w.length());
    for k in 0..40 {
        let p = w.at(k as f32 * 15.7);
        assert!((p.curve - 0.01).abs() < 0.0025, "{} {}", k, p.curve);
        // 25 m/s auf 100 m Radius: atan(6.25 / 9.81) wären 32 Grad, erlaubt sind zwölf
        assert!((p.bank - 12.0).abs() < 1e-3 && p.right.y < -0.2, "{p:?}");
        assert!((p.pos.xz().length() - 100.0).abs() < 1.5);
        let n = w.nearest(p.pos.xz() * 0.97);
        assert!((n.side - 3.0).abs() < 0.2, "{n:?}");
    }
    assert!((w.at(-5.0).pos - w.at(w.length() - 5.0).pos).length() < 1e-2);
    assert!((w.ahead(620.0, 5.0) - (w.length() - 615.0)).abs() < 1e-2 && w.ahead(5.0, 1.0) < 0.0);
}
#[test]
fn following_ends_even_where_nothing_is_nearest() {
    let mut d = road("");
    ring(&mut d);
    let w = Way::new(&d, |_, _| 0.0).unwrap();
    assert!((w.follow(Vec2::ZERO, 50.0).away - 100.0).abs() < 1.5);
    // Kaputte Zahlen aus einem Skript
    assert!(w.follow(Vec2::NAN, 50.0).away.is_nan());
}
#[test]
fn it_never_climbs_steeper_than_allowed() {
    let mut d = road("0 0\n400 0");
    d.grade = Some(6.0);
    let hill = |x: f32, _: f32| 30.0 * (-((x - 200.0) / 40.0).powi(2)).exp();
    let w = Way::new(&d, hill).unwrap();
    let most = w.points().map(|p| p.grade.abs()).fold(0.0, f32::max);
    assert!(most < 0.0605, "{most}");
    let top = w.at(200.0).pos.y;
    assert!(top > 6.0 && top < 24.0, "{top}");
    // Vorgegebene Höhen gelten
    d.columns = "x z y".into();
    d.rows = "0 0 5\n200 0\n400 0 9".into();
    let w = Way::new(&d, hill).unwrap();
    assert!((w.at(0.0).pos.y - 5.0).abs() < 1e-3 && (w.at(400.0).pos.y - 9.0).abs() < 1e-3);
}
#[test]
fn following_stays_on_its_own_stretch() {
    // Acht, die sich in der Mitte kreuzt
    let mut d = road("-80 -40\n0 0\n80 40\n120 0\n80 -40\n0 0.01\n-80 40\n-120 0");
    d.closed = true;
    let w = Way::new(&d, |_, _| 0.0).unwrap();
    let (mut s, mut gone) = (0.0, 0.0);
    while gone < w.length() - 1.0 {
        let n = w.follow(w.at(gone).pos.xz() + Vec2::new(0.4, 0.2), s);
        assert!(w.ahead(gone, n.s).abs() < 1.5, "{gone} {n:?}");
        (s, gone) = (n.s, gone + 1.3);
    }
}
#[test]
fn searching_agrees_with_trying_everything() {
    let w = Way::new(&road("0 0\n60 -90\n200 -40\n180 150\n-50 120"), |_, _| 0.0).unwrap();
    let mut x = 1u32;
    for _ in 0..300 {
        let mut r = || {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            (x >> 8) as f32 / 16777216.0
        };
        let p = Vec2::new(r() * 500.0 - 150.0, r() * 500.0 - 200.0);
        let all = w.points().map(|q| q.pos.xz().distance(p)).fold(f32::MAX, f32::min);
        let n = w.nearest(p);
        assert!(n.away <= all + 1e-3 && all < n.away + 0.3, "{p} {n:?} {all}");
        assert!(w.touches(p - 1.0, p + 1.0, 0.0) || n.away > 6.0);
    }
}

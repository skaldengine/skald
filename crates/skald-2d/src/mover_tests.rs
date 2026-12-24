use super::*;
fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
fn world(list: &[Solid]) -> Solids {
    let mut s = Solids::default();
    list.iter().for_each(|x| s.add(*x));
    s
}
fn slope(a: Vec2, b: Vec2, l: f32, r: f32) -> Solid {
    Solid { form: Form::Slope(l, r), ..Solid::rect(a, b) }
}
/// Laufen und fallen wie ein Spieler, 60 Schritte je Sekunde
fn walk(m: &mut Mover, s: &Solids, mut at: Vec2, vx: f32, n: usize) -> Vec2 {
    for _ in 0..n {
        m.vel.x = vx;
        m.vel.y -= 30.0 / 60.0;
        at = m.step(s, at, 1, 1.0 / 60.0);
    }
    at
}
#[test]
fn lands_exactly_and_stops_at_the_wall() {
    let s = world(&[Solid::rect(v(-10.0, -1.0), v(10.0, 0.0)), Solid::rect(v(3.0, 0.0), v(4.0, 3.0))]);
    let mut m = Mover::new(v(0.3, 0.5));
    let at = walk(&mut m, &s, v(0.0, 4.0), 5.0, 120);
    assert!(m.ground && m.wall == 1.0, "{m:?}");
    assert_eq!(at.y, 0.5);
    assert!((at.x - 2.7).abs() < 0.002, "{at}");
}
#[test]
fn very_fast_things_do_not_pass_through() {
    let s = world(&[Solid::rect(v(-50.0, -0.1), v(50.0, 0.0))]);
    let mut m = Mover::new(v(0.3, 0.5));
    m.vel.y = -900.0;
    let at = m.step(&s, v(0.0, 9.0), 1, 1.0 / 60.0);
    assert!(m.ground && at.y == 0.5);
}
#[test]
fn walks_up_over_and_down_a_slope_without_leaving_it() {
    let s = world(&[
        Solid::rect(v(-10.0, -1.0), v(2.0, 0.0)),
        slope(v(2.0, -1.0), v(4.0, 2.0), 1.0, 3.0),
        Solid::rect(v(4.0, -1.0), v(6.0, 2.0)),
        slope(v(6.0, -1.0), v(10.0, 2.0), 3.0, 1.0),
        Solid::rect(v(10.0, -1.0), v(20.0, 0.0)),
    ]);
    for (from, vx) in [(0.0, 6.0), (15.0, -6.0)] {
        let mut m = Mover::new(v(0.3, 0.5));
        let mut at = v(from, 0.5);
        at = walk(&mut m, &s, at, 0.0, 2);
        let mut top = 0.0f32;
        for i in 0..130 {
            at = walk(&mut m, &s, at, vx, 1);
            assert!(m.ground, "in the air at {at} after {i}, {vx}");
            assert_eq!(m.wall, 0.0, "{at}");
            top = top.max(at.y);
        }
        assert!((top - 2.5).abs() < 0.01 && at.y == 0.5, "{top} {at}");
    }
}
#[test]
fn jumps_through_a_one_way_floor_and_stands_on_it() {
    let thin = Solid { one_way: true, ..Solid::rect(v(-2.0, 1.8), v(2.0, 2.0)) };
    let s = world(&[Solid::rect(v(-10.0, -1.0), v(10.0, 0.0)), thin]);
    let mut m = Mover::new(v(0.3, 0.5));
    m.vel.y = 13.0;
    let at = walk(&mut m, &s, v(0.0, 0.5), 0.0, 80);
    assert_eq!(at.y, 2.5);
    m.drop = true;
    let at = walk(&mut m, &s, at, 0.0, 80);
    assert_eq!(at.y, 0.5);
}
#[test]
fn a_corner_above_pushes_aside() {
    let s = world(&[Solid::rect(v(0.15, 2.0), v(3.0, 3.0))]);
    let mut m = Mover::new(v(0.3, 0.5));
    m.vel.y = 10.0;
    let mut at = v(0.0, 1.45);
    for _ in 0..4 {
        at = m.step(&s, at, 1, 1.0 / 60.0);
    }
    assert!(at.y > 1.9 && at.x < -0.14 && !m.ceiling, "{at} {m:?}");
}
#[test]
fn rides_and_gets_pushed() {
    let mut s = world(&[Solid::rect(v(-10.0, -1.0), v(10.0, 0.0))]);
    let mut lift = Solid { owner: 7, ..Solid::rect(v(-1.0, 1.0), v(1.0, 1.2)) };
    let mut m = Mover::new(v(0.3, 0.5));
    let mut at = v(0.0, 1.71);
    s.live = vec![lift];
    at = walk(&mut m, &s, at, 0.0, 3);
    assert_eq!(m.on, 7);
    for _ in 0..60 {
        lift.drift = v(0.05, 0.03);
        (lift.min, lift.max) = (lift.min + lift.drift, lift.max + lift.drift);
        s.live = vec![lift];
        at = walk(&mut m, &s, at, 0.0, 1);
        assert!(m.ground && m.on == 7);
    }
    assert!((at - v(3.0, 3.5)).length() < 0.02, "{at}");
    // Von der Seite
    let mut wall = Solid { owner: 8, ..Solid::rect(v(-3.0, 0.0), v(-2.0, 2.0)) };
    let mut m = Mover::new(v(0.3, 0.5));
    at = v(-1.6, 0.5);
    for _ in 0..40 {
        wall.drift = v(0.05, 0.0);
        (wall.min.x, wall.max.x) = (wall.min.x + 0.05, wall.max.x + 0.05);
        s.live = vec![wall];
        at = walk(&mut m, &s, at, 0.0, 1);
    }
    assert!((at.x - 0.3).abs() < 0.01 && !m.crushed, "{at}");
}
/// Ein Boden, der schneller zur Seite als nach oben fährt, hebt einen Landenden an, statt ihn hinauszuwerfen
#[test]
fn a_lift_moving_aside_picks_up_who_lands_on_it() {
    let mut s = world(&[Solid::rect(v(-10.0, -1.0), v(10.0, 0.0))]);
    let mut lift = Solid { owner: 7, ..Solid::rect(v(-2.0, 1.0), v(2.0, 1.2)) };
    let mut m = Mover::new(v(0.3, 0.5));
    let mut at = v(0.0, 1.71);
    for n in 0..20 {
        lift.drift = v(0.03, 0.02);
        (lift.min, lift.max) = (lift.min + lift.drift, lift.max + lift.drift);
        s.live = vec![lift];
        at = walk(&mut m, &s, at, 0.0, 1);
        assert!(m.ground && m.on == 7 && !m.crushed, "{at} after {n}");
    }
    assert!((at - v(0.57, 2.1)).length() < 0.02, "{at}");
}
/// Einmal je Bild mitfahren und dazwischen zwei halbe Schritte gehen führt an denselben Ort wie ein ganzer
#[test]
fn riding_and_walking_apart_end_at_the_same_place() {
    let mut s = world(&[Solid::rect(v(-10.0, -1.0), v(10.0, 0.0))]);
    let mut lift = Solid { owner: 7, ..Solid::rect(v(-2.0, 1.0), v(2.0, 1.2)) };
    s.live = vec![lift];
    let (mut a, mut b) = (Mover::new(v(0.3, 0.5)), Mover::new(v(0.3, 0.5)));
    let (mut p, mut q) = (v(0.0, 1.7), v(0.0, 1.7));
    for n in 0..60 {
        let half = 0.5 / 60.0;
        for _ in 0..2 {
            b.vel = v(1.0, b.vel.y - 30.0 * half);
            q = b.walk(&s, q, 1, half);
        }
        p = walk(&mut a, &s, p, 1.0, 1);
        assert!((p - q).length() < 1e-3, "{p} {q} after {n}");
        lift.drift = v(0.03, 0.02);
        (lift.min, lift.max) = (lift.min + lift.drift, lift.max + lift.drift);
        s.live = vec![lift];
        q = b.carry(&s, q, 1);
        p = a.carry(&s, p, 1);
        assert!(b.ground && b.on == 7 && !b.crushed, "{q} after {n}");
        // `a` ging schon mit: Im nächsten Schritt steht der Boden still
        s.live = vec![Solid { drift: Vec2::ZERO, ..lift }];
    }
    assert!((q - v(2.8, 2.9)).length() < 0.02, "{q}");
}
#[test]
fn seen_from_above_it_slides_around_corners() {
    let s = world(&[Solid::rect(v(1.0, -2.0), v(2.0, 0.1))]);
    let mut m = Mover { top_down: true, corner: 0.25, ..Mover::new(v(0.3, 0.3)) };
    let mut at = v(0.0, 0.3);
    for _ in 0..90 {
        m.vel = v(3.0, 0.0);
        at = m.step(&s, at, 1, 1.0 / 60.0);
    }
    assert!(at.x > 3.0 && at.y > 0.39, "{at}");
}

//! Figuren auf festen Körpern: Treppen, Schrägen, Brücken, Plattformen, Decken, schnelle Bewegung.
mod hilfe;
mod leer;
mod sitz;
use glam::Vec3;
use hilfe::{Lauf, Quader, quader, stairs};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.02
}

#[test]
fn stairs_carry_up_and_down() {
    for speed in [1.6, 5.5] {
        let mut boxes = stairs(12, 0.18, 0.3);
        boxes.push(quader([0.0, 1.08, -9.6], [1.5, 1.08, 6.0]));
        let mut l = Lauf::new(&format!("treppe{speed}"), [0.0, 0.0, 2.0], &boxes);
        l.walk(0.0, 0.0, 0.5);
        let top = l.walk(0.0, -speed, 7.0 / speed);
        assert!(near(top.pos.y, 2.16) && top.pos.z < -4.0, "{top:?}");
        let end = l.walk(0.0, speed, 7.0 / speed);
        assert!(near(end.pos.y, 0.0), "{end:?}");
        let floor = |z: f32| if z >= 0.0 { 0.0 } else { ((-z / 0.3).floor() + 1.0).min(12.0) * 0.18 };
        for (a, b) in l.steps() {
            assert!(b.grounded, "{b:?}");
            // Auf einer Stufe, nie darin oder darüber
            let (lo, hi) = (floor(b.pos.z + 0.01), floor(b.pos.z - 0.01));
            assert!(near(b.pos.y, lo) || near(b.pos.y, hi), "{b:?}");
            // Körper und Hüfte steigen gleichmäßig
            let climb = 0.65 * speed * l.dt + 0.022;
            assert!((b.smooth - a.smooth).abs() < climb, "{} {b:?}", b.smooth - a.smooth);
            assert!((b.hips - a.hips).abs() < climb + 0.02, "{} {b:?}", b.hips - a.hips);
            // Kein Fuß in einer Stufe: Knöchel 8,5 cm über der Sohle
            for f in b.feet {
                assert!(f.y - floor(f.z).max(0.0) > 0.03, "{} {b:?}", f.y - floor(f.z));
            }
        }
    }
}

#[test]
fn feet_stand_on_their_own_steps() {
    // Zwei Stufen nebeneinander: Standfuß links 25 cm höher
    let boxes = [quader([-1.0, 0.125, 0.0], [1.0, 0.125, 1.0])];
    let mut l = Lauf::new("fuesse", [0.03, 0.0, 0.0], &boxes);
    let b = l.walk(0.0, 0.0, 1.0);
    let (left, right) = (b.feet[0].y, b.feet[1].y);
    assert!((left - right).abs() > 0.2 && right < 0.12 && left > 0.3, "{b:?}");
}

#[test]
fn slopes_up_to_the_limit() {
    let ramp = |deg: f32| {
        // Oberkante beginnt bei z = 0 und steigt nach −z
        let (s, c) = deg.to_radians().sin_cos();
        let (l, h) = (4.0, 0.2);
        let at = [0.0, l * s - h * c, -l * c - h * s];
        [Quader { rot: [0.0, deg, 0.0], ..quader(at, [2.0, h, l]) }]
    };
    let mut l = Lauf::new("rampe40", [0.0, 0.0, 1.0], &ramp(40.0));
    let b = l.walk(0.0, -2.0, 2.5);
    let want = -b.pos.z * 40f32.to_radians().tan();
    assert!(b.pos.z < -2.0 && (b.pos.y - want).abs() < 0.03 && b.grounded, "{b:?} {want}");
    let still = l.walk(0.0, 0.0, 0.5);
    assert!(l.walk(0.0, 0.0, 1.0).pos.distance(still.pos) < 1e-3);
    l.walk(0.0, 2.0, 2.5);
    assert!(l.film.iter().all(|b| b.grounded), "nobody hops down a slope");
    // Steiler: kein Aufstieg, und wer darauf abgesetzt wird, rutscht herunter
    let mut l = Lauf::new("rampe60", [0.0, 0.0, 1.0], &ramp(60.0));
    let b = l.walk(0.0, -5.0, 2.0);
    assert!(b.pos.y < 0.45 && b.pos.z > -0.3, "{b:?}");
    l.eval("held:teleport(v3(0, 3.6, -2))");
    l.eval("held.vel = v3()");
    let b = l.walk(0.0, 0.0, 2.0);
    assert!(b.pos.y < 0.1 && b.grounded, "{b:?}");
}

#[test]
fn bridge_above_and_below() {
    let deck = [quader([0.0, 2.9, 0.0], [1.5, 0.1, 6.0])];
    let mut l = Lauf::new("bruecke", [0.0, 0.0, 9.0], &deck);
    let b = l.walk(0.0, -4.0, 4.0);
    assert!(b.pos.z < -6.0 && l.film.iter().all(|b| near(b.pos.y, 0.0) && b.grounded));
    l.film.clear();
    l.eval("held:teleport(v3(0, 3, 5))");
    l.walk(0.0, -4.0, 2.5);
    assert!(l.film.iter().all(|b| near(b.pos.y, 3.0) && b.grounded), "{:?}", l.film.last());
    assert_eq!(l.eval("return held.ground ~= nil"), "true");
    assert_eq!(l.eval("return world:ground(0, 0), world:ground(0, 0, 5) > 2.9, world:ground(0, 0, 2)"), "0 true 0");
    // Über das Ende hinaus: fallen und landen
    let b = l.walk(0.0, -4.0, 2.0);
    assert!(l.film.iter().any(|b| !b.grounded) && b.grounded && near(b.pos.y, 0.0), "{b:?}");
    // Darunter springen: der Kopf stößt an, niemand landet oben
    l.eval("held:teleport(v3(0, 0, 0)); held.vel = v3(); held.jump = 12");
    let from = l.film.len();
    l.walk(0.0, 0.0, 1.5);
    let top = l.film[from..].iter().fold(0f32, |t, b| t.max(b.pos.y));
    assert!((0.6..1.02).contains(&top) && near(l.film.last().unwrap().pos.y, 0.0), "{top}");
}

#[test]
fn low_ceiling_stops() {
    let boxes = [quader([0.0, 2.0, -3.0], [2.0, 0.4, 1.0])];
    let mut l = Lauf::new("decke", [0.0, 0.0, 0.0], &boxes);
    let b = l.walk(0.0, -3.0, 2.0);
    assert!(b.pos.z > -2.0 && near(b.pos.y, 0.0), "{b:?}");
}

#[test]
fn platforms_carry_and_turn() {
    let lift = Quader { name: "lift".into(), ..quader([0.0, 0.2, 0.0], [1.5, 0.1, 1.5]) };
    let mut l = Lauf::new("plattform", [1.0, 0.3, 0.0], &[lift]);
    l.walk(0.0, 0.0, 0.3);
    l.eval("local p = world:find('lift'); function zieh(dt) p.pos += v3(0, 1, -2) * dt; p.yaw += 45 * dt end");
    let b = l.walk(0.0, 0.0, 2.0);
    // Zwei Meter hoch, vier nach vorn, eine Vierteldrehung nach links: von rechts nach hinten
    assert!(b.pos.distance(Vec3::new(0.0, 2.3, -5.0)) < 0.12, "{b:?}");
    assert!(l.film.iter().all(|b| b.grounded));
    assert!((b.yaw - 90.0).abs() < 2.5, "{b:?}");
    // Füße rutschen nicht auf der Plattform
    assert!((b.feet[0].y - 2.3 - 0.085).abs() < 0.03, "{b:?}");
    // Abwärts, schneller als man fällt, bleibt sie kleben oder fällt und landet wieder
    l.eval("local p = world:find('lift'); function zieh(dt) p.pos -= v3(0, 1.5, 0) * dt end");
    let b = l.walk(0.0, 0.0, 1.0);
    let y: f32 = l.eval("return world:find('lift').pos.y").parse().unwrap();
    assert!((b.pos.y - y - 0.1).abs() < 0.04 && b.grounded, "{b:?} {y}");
    // Wer abspringt, behält den Schwung
    l.eval("local p = world:find('lift'); function zieh(dt) p.pos += v3(4, 0, 0) * dt end");
    let a = l.walk(0.0, 0.0, 0.3);
    l.eval("held.jump = 5");
    let b = l.walk(0.0, 0.0, 0.4);
    assert!(b.pos.x - a.pos.x > 1.2, "{a:?} {b:?}");
}

#[test]
fn moving_walls_push() {
    let wall = Quader { name: "wand".into(), ..quader([2.0, 1.0, 0.0], [0.2, 1.0, 2.0]) };
    let mut l = Lauf::new("schub", [0.0, 0.0, 0.0], &[wall]);
    l.eval("local p = world:find('wand'); function zieh(dt) p.pos -= v3(1.5, 0, 0) * dt end");
    let b = l.walk(0.0, 0.0, 2.0);
    assert!((b.pos.x + 1.5).abs() < 0.1 && near(b.pos.y, 0.0), "{b:?}");
}

#[test]
fn nothing_is_too_fast() {
    // Dünne Wand, 40 m/s, auch mit 20 Bildern je Sekunde
    for dt in [1.0 / 60.0, 0.05, 0.1] {
        let boxes = [quader([0.0, 1.5, -10.0], [6.0, 1.5, 0.05]), quader([0.0, 0.1, -5.0], [6.0, 0.1, 0.4])];
        let mut l = Lauf::new(&format!("schnell{dt}"), [0.0, 0.0, 0.0], &boxes);
        l.dt = dt;
        l.walk(0.0, -40.0, 2.0);
        assert!(l.film.iter().all(|b| b.pos.z > -9.8), "{dt} {:?}", l.film.last());
        // Aus 60 m Höhe auf ein dünnes Brett
        let board = [quader([0.0, 5.0, 0.0], [2.0, 0.02, 2.0])];
        let mut l = Lauf::new(&format!("fall{dt}"), [0.0, 60.0, 0.0], &board);
        l.dt = dt;
        let b = l.walk(0.0, 0.0, 5.0);
        assert!(near(b.pos.y, 5.02) && b.grounded, "{dt} {b:?}");
    }
}

#[test]
fn cliffs_of_small_ledges_stay_cliffs() {
    // Stufen von 30 cm Höhe und 8 cm Tiefe: 75 Grad steil, keine Treppe
    let mut l = Lauf::new("klippe", [0.0, 0.0, 1.0], &stairs(30, 0.3, 0.08));
    for x in [0.0, 1.0, -1.0] {
        l.walk(x, -4.0, 2.0);
        assert!(l.film.iter().all(|b| b.pos.y < 0.75), "{:?}", l.film.last());
    }
}

/// Haufen aus schiefen Blöcken, immer derselbe
fn rubble() -> Vec<Quader> {
    let mut s = 7u32;
    let mut r = || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        (s >> 8) as f32 / (1 << 24) as f32
    };
    (0..60)
        .map(|_| {
            let at = [r() * 8.0 - 4.0, r() * 0.5, r() * 8.0 - 4.0];
            let half = [0.2 + r() * 0.5, 0.15 + r() * 0.4, 0.2 + r() * 0.5];
            Quader { rot: [r() * 360.0, r() * 80.0 - 40.0, r() * 80.0 - 40.0], ..quader(at, half) }
        })
        .collect()
}
#[test]
fn rubble_never_traps() {
    let boxes = rubble();
    let mut l = Lauf::new("geroell", [0.0, 2.0, 0.0], &boxes);
    let mut bad = vec![];
    for k in 0..48 {
        let (r, t) = (0.5 + (k % 7) as f32 * 0.5, k as f32 * 1.3);
        l.eval(&format!("held:teleport(v3({}, 2, {})); held.vel = v3()", r * t.sin(), r * t.cos()));
        l.walk(0.0, 0.0, 0.7);
        // Wer nicht weiterkommt, versucht es woanders, so wie ein Spieler
        let mut out = false;
        for turn in 0..40 {
            // Nach außen, mal weiter links, mal weiter rechts
            let p = l.film.last().unwrap().pos;
            let (s, c) = (p.x.atan2(p.z) + 1.9 * (turn as f32 * 2.4 + k as f32).sin()).sin_cos();
            let d = Vec3::new(s, 0.0, c) * 3.0;
            out = out || l.walk(d.x, d.z, 1.0).pos.with_y(0.0).length() > 5.5;
        }
        if !out {
            bad.push(l.film.last().unwrap().pos);
        }
    }
    assert!(bad.is_empty(), "{} trapped: {bad:?}", bad.len());
    for (a, b) in l.steps() {
        // Teleporte beginnen in 2 m Höhe
        assert!((b.pos.y - a.pos.y).abs() < 0.62 || near(b.pos.y, 2.0) || b.pos.y > 1.9, "{a:?} {b:?}");
    }
    // Dieselbe Eingabe gibt denselben Lauf
    let mut again = Lauf::new("geroell2", [0.0, 2.0, 0.0], &boxes);
    again.eval("held:teleport(v3(0, 2, 0.5)); held.vel = v3()");
    again.walk(0.0, 0.0, 0.7);
    let want: Vec<_> = l.film[..42].to_vec();
    assert_eq!(again.film, want);
}

/// Zwischen zwei Wänden, unter denen man nur geduckt hindurchkommt: Wer sich dort aufrichtet und gegen eine läuft,
/// bekommt die Hilfe aus Löchern. Geduckt darf sie ihn nicht festhalten
#[test]
fn ducking_leads_out_from_between_low_walls() {
    let wall = |z| quader([0.0, 2.64, z], [2.0, 1.44, 0.15]);
    let side = |x| quader([x, 2.0, 0.0], [0.15, 2.0, 4.0]);
    let mut l = Lauf::new("geduckt", [0.0, 0.0, 0.0], &[wall(-0.5), wall(0.5), side(-1.0), side(1.0)]);
    l.walk(0.0, 0.0, 0.3);
    let held = l.walk(0.0, 2.0, 1.2);
    assert!(held.pos.z.abs() < 0.2, "{held:?}");
    l.eval("held.low = 0.6");
    let out = l.walk(0.0, -2.0, 1.5);
    assert!(out.pos.z < -1.5, "{out:?}");
}

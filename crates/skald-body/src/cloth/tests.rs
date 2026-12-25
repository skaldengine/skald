use super::*;
use glam::{Quat, Vec3};

const DT: f32 = 1.0 / 60.0;
/// Umhang mit sieben Bahnen, 1,2 m lang, hinter dem Rücken
fn cape() -> Net {
    let at = |c: usize, r: usize| Vec3::new(c as f32 * 0.11 - 0.33, -(r as f32) * 0.2, 0.20 + 0.01 * r as f32);
    Net::new((0..7).flat_map(|c| (0..7).map(move |r| at(c, r))).collect(), 7, 7, false)
}
fn flat(_: f32, _: f32) -> (f32, Vec3) {
    (0.0, Vec3::Y)
}
fn env<'a>(at: Vec3, body: &'a [Cone]) -> Env<'a> {
    Env {
        dt: DT,
        at: (Quat::IDENTITY, at),
        scale: 1.0,
        unit: 1.0,
        drape: Quat::IDENTITY,
        lifted: &[],
        body,
        wind: Vec3::ZERO,
        gravity: Vec3::NEG_Y * 9.81,
        drag: 0.0,
        ground: &flat,
        detail: 1.0,
    }
}
fn body(at: Vec3) -> Vec<Cone> {
    let p = |x: f32, y: f32| at + Vec3::new(x, y, 0.0);
    vec![
        Cone::new(p(0.0, -0.5), p(0.0, 0.0), 0.16, 0.18),
        Cone::new(p(-0.1, -0.5), p(-0.1, -1.4), 0.10, 0.06),
        Cone::new(p(0.1, -0.5), p(0.1, -1.4), 0.10, 0.06),
    ]
}
/// Größte Dehnung längs
fn stretch(n: &Net, c: &Cloth) -> f32 {
    let warp = n.threads.iter().filter(|t| t.tie == net::Tie::Warp);
    warp.map(|t| c.p[t.a as usize].distance(c.p[t.b as usize]) / t.len - 1.0).fold(0.0, f32::max)
}

#[test]
fn hangs_still() {
    let (n, mut c, b) = (cape(), Cloth::default(), body(Vec3::Y * 1.5));
    for _ in 0..240 {
        c.step(&n, &ClothDesc::default(), &env(Vec3::Y * 1.5, &b));
    }
    let was = c.p.clone();
    c.step(&n, &ClothDesc::default(), &env(Vec3::Y * 1.5, &b));
    let most = was.iter().zip(&c.p).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
    assert!(most < 1e-3 && stretch(&n, &c) < 0.01, "moves {most}, stretched {}", stretch(&n, &c));
}
#[test]
fn a_sprint_and_a_stop_neither_tear_nor_pierce() {
    let (n, mut c) = (cape(), Cloth::default());
    let (mut z, mut v, mut high) = (0.0, 0.0f32, 0.0f32);
    let (mut long, mut deep_most) = (0.0f32, 0.0f32);
    for k in 0..300 {
        let want = if (30..180).contains(&k) { -7.0 } else { 0.0 };
        v += (want - v).clamp(-26.0 * DT, 26.0 * DT);
        z += v * DT;
        let at = Vec3::new(0.0, 1.5, z);
        let b = body(at);
        c.step(&n, &ClothDesc::default(), &env(at, &b));
        assert!(stretch(&n, &c) < 0.05, "{k}: stretched by {}", stretch(&n, &c));
        long = long.max(stretch(&n, &c));
        for (i, p) in c.p.iter().enumerate().filter(|(i, _)| i % 7 > 0) {
            let deep = b.iter().map(|b| b.gap((*p).into())).fold(f32::MAX, f32::min);
            deep_most = deep_most.min(deep);
            assert!(deep > -0.012 && p.y > -0.01, "{k}: point {i} at {p} is {deep} inside");
        }
        if (100..180).contains(&k) {
            high = high.max(c.p[6].y);
        }
    }
    println!("sprint: hem up to {high:.2} m, stretched {long:.3}, {deep_most:.3} inside");
    // Im Sprint weht er deutlich, danach hängt er wieder
    assert!(high > 0.45, "{high}");
    assert!(c.p[6].y < 0.36, "{}", c.p[6].y);
}
#[test]
fn far_away_it_is_coarse_but_calm() {
    // Jedes vierte Bild und so grob es geht: weht im Lauf, hängt danach, zappelt nicht
    let (n, mut c, dt) = (cape(), Cloth::default(), DT * 4.0);
    let (mut z, mut high) = (0.0, 0.0f32);
    for k in 0..120 {
        z -= if (10..60).contains(&k) { 5.0 * dt } else { 0.0 };
        let at = Vec3::new(0.0, 1.5, z);
        let b = body(at);
        c.step(&n, &ClothDesc::default(), &Env { dt, detail: 0.05, ..env(at, &b) });
        // Ein Schritt je Haltung: Beim Anhalten dehnt er sich für ein Bild um bis zu 15 %, fern der Kamera wenige Pixel
        assert!(stretch(&n, &c) < 0.2, "{k}: stretched by {}", stretch(&n, &c));
        high = high.max(c.p[6].y);
    }
    let was = c.p.clone();
    c.step(
        &n,
        &ClothDesc::default(),
        &Env { dt, detail: 0.05, ..env(Vec3::new(0.0, 1.5, z), &body(Vec3::new(0.0, 1.5, z))) },
    );
    let most = was.iter().zip(&c.p).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
    println!("coarse: hem up to {high:.2} m, still moves {most:.4} m");
    assert!(high > 0.36 && c.p[6].y < 0.36 && most < 0.01, "{high} {} {most}", c.p[6].y);
}
#[test]
fn heavy_cloth_minds_the_wind_less() {
    let lift = |weight: f32| {
        let (n, mut c) = (cape(), Cloth::default());
        let d = ClothDesc { weight, ..Default::default() };
        for _ in 0..300 {
            c.step(&n, &d, &Env { wind: Vec3::Z * 5.0, ..env(Vec3::Y * 1.5, &[]) });
        }
        c.p[3 * 7 + 6].y
    };
    let (silk, wool) = (lift(0.15), lift(2.0));
    assert!(silk > wool + 0.2, "{silk} {wool}");
}
#[test]
fn a_leg_moves_the_cloth_between_its_points() {
    // Ein schmales Bein zwischen zwei Bahnen
    let (n, mut c) = (cape(), Cloth::default());
    for k in 0..60 {
        let z = -0.2 + 0.6 * (k as f32 / 40.0).min(1.0);
        let leg = [Cone::new(Vec3::new(0.055, 1.0, 0.0), Vec3::new(0.055, 0.5, z), 0.03, 0.03)];
        c.step(&n, &ClothDesc::default(), &env(Vec3::Y * 1.5, &leg));
    }
    let knee = Vec3::new(0.055, 0.5, 0.4);
    let mid = (c.p[3 * 7 + 5] + c.p[4 * 7 + 5]) * 0.5;
    assert!(mid.z > 0.36, "{mid} {knee}");
}
#[test]
fn same_input_same_bits_and_cheap() {
    // Das schnellste von vielen Stücken zählt: Auf einem vollen Rechner sind die anderen unterbrochen worden
    let mut best = f64::MAX;
    let mut run = |detail: f32| {
        let (n, mut c) = (cape(), Cloth::default());
        for part in 0..60 {
            let t = std::time::Instant::now();
            for k in 0..100 {
                let at = Vec3::new(((part * 100 + k) as f32 * 0.05).sin(), 1.5, 0.0);
                c.step(&n, &ClothDesc::default(), &Env { detail, ..env(at, &body(at)) });
            }
            best = best.min(t.elapsed().as_secs_f64() * 1e4);
        }
        println!("detail {detail}: {best:.1} µs per frame, 49 points");
        c.p
    };
    assert_eq!(run(1.0), run(1.0));
    run(0.05);
}
#[test]
fn a_skirt_does_not_stay_on_a_hanging_arm() {
    // Ein Rock aus zwölf Bahnen. Der Arm steckt darunter und hängt dann ruhig neben der Hüfte
    let at = |c: usize, r: usize| {
        let (s, k) = (c as f32 / 12.0 * std::f32::consts::TAU).sin_cos();
        Vec3::new(s, 0.0, k) * (0.17 + 0.02 * r as f32) - Vec3::Y * 0.12 * r as f32
    };
    let far = |outside: bool| {
        let n = Net::new((0..12).flat_map(|c| (0..6).map(move |r| at(c, r))).collect(), 12, 6, true);
        let mut c = Cloth::default();
        for k in 0..180 {
            let x = 0.10 + 0.17 * (k as f32 / 60.0).min(1.0);
            let arm = Cone::new(Vec3::new(x, 1.3, 0.0), Vec3::new(x, 0.75, 0.0), 0.06, 0.05);
            c.step(&n, &ClothDesc::default(), &env(Vec3::Y * 1.1, &[Cone { outside, ..arm }]));
        }
        (0..12).map(|i| c.p[i * 6 + 2].x).fold(0.0, f32::max)
    };
    let (over, under) = (far(false), far(true));
    println!("skirt beside the arm: {under:.3} m, on it: {over:.3} m");
    assert!(over > 0.24 && under < 0.19, "{over} {under}");
}
/// Ein Druck von beiden Seiten: Wer seine Breite behalten soll, wird nicht zusammengeschoben
#[test]
fn keeps_its_width_when_it_should() {
    let narrow = |wide: f32| {
        let (n, mut c) = (cape(), Cloth::default());
        let d = ClothDesc { wide, ..Default::default() };
        let mut least = 1.0f32;
        for k in 0..90 {
            let x = 0.45 - 0.25 * (k as f32 / 60.0).min(1.0);
            let arm = |x: f32| Cone::new(Vec3::new(x, 1.4, 0.2), Vec3::new(x, 0.2, 0.2), 0.08, 0.08);
            c.step(&n, &d, &env(Vec3::Y * 1.5, &[arm(x), arm(-x)]));
            let weft = n.threads.iter().filter(|t| t.tie == net::Tie::Weft);
            let part = |t: &net::Thread| c.p[t.a as usize].distance(c.p[t.b as usize]) / t.len;
            least = weft.map(part).fold(least, f32::min);
        }
        least
    };
    let (folds, keeps) = (narrow(0.5), narrow(0.95));
    println!("narrowest thread {folds:.2} with folds, {keeps:.2} without");
    assert!(folds < 0.5 && keeps > 0.7, "{folds} {keeps}");
}
/// Was ein Arm trägt, geht mit ihm, der Rest bleibt hängen
#[test]
fn an_arm_takes_its_part_along() {
    let (n, mut c) = (cape(), Cloth::default());
    let up: Vec<_> =
        (0..n.rest.len()).map(|i| Vec3::Y * if i / n.rows > 4 { 0.3 } else { 0.0 }).map(Into::into).collect();
    for k in 0..120 {
        let e = Env { lifted: if k < 60 { &[] } else { &up }, ..env(Vec3::Y * 1.5, &[]) };
        c.step(&n, &ClothDesc { room: 0.2, ..Default::default() }, &e);
    }
    let high = |col: usize| c.p[col * n.rows + 2].y - (1.5 + n.rest[col * n.rows + 2].y);
    println!("far column {:.2} m, lifted column {:.2} m", high(0), high(6));
    assert!(high(0) < 0.05 && high(6) > 0.2);
}

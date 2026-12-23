//! Gewebtes, Gestricktes und Leder.
use crate::Look;
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, rnd, st};
use std::f32::consts::{PI, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

fn round(a: f32) -> f32 {
    (1.0 - (a / 0.5).powi(2)).max(0.0).sqrt()
}
/// Gewebe: welcher Faden oben liegt. `rapport`: über wie viele Kettfäden der Schuss läuft, `step`: Versatz je Reihe
struct Thread {
    h: f32,
    warp: bool,
    rnd: f32,
    twist: f32,
}
fn weave(t: Tile, p: Vec2, n: i32, over: i32, rapport: i32) -> Thread {
    let q = p * n as f32 + 0.10 * Vec2::new(t.fbm(p, [24; 2], 3, 0.5, 91), t.fbm(p, [24; 2], 3, 0.5, 92));
    let (i, f) = (q.floor(), q - q.floor() - 0.5);
    let up = (i.x as i32 + i.y as i32).rem_euclid(rapport) < over;
    let bow = |a: f32| 0.55 + 0.45 * (a * PI).cos();
    let (a, b) =
        (round(f.x) * if up { 0.9 } else { 0.5 * bow(f.y) }, round(f.y) * if up { 0.5 * bow(f.x) } else { 0.9 });
    let warp = a > b;
    let (k, along) = if warp { (i.x as i32, q.y) } else { (i.y as i32 + 512, q.x) };
    let side = if warp { f.x } else { f.y };
    Thread {
        h: a.max(b),
        warp,
        rnd: rnd(k.rem_euclid(if warp { n } else { n + 512 }), 3, 93),
        twist: ((along * 2.0 + side * 1.5) * TAU).sin(),
    }
}
pub fn linen(l: &Look) -> Surface {
    let (t, tone) = (l.tile(71), l.tone(0.46, 0.40, 0.31));
    Surface::new(l.px, 0.20, 0.0013, |p| {
        let w = weave(t, p, 64, 1, 2);
        let slub = t.fbm(p, if w.warp { [40, 3] } else { [3, 40] }, 3, 0.6, 1);
        let c = tone * (0.45 + 0.60 * w.h) * (0.90 + 0.22 * w.rnd + 0.18 * slub + 0.05 * w.twist);
        Texel::new(c, w.h + 0.12 * slub + 0.03 * w.twist, 0.94)
    })
}
pub fn denim(l: &Look) -> Surface {
    let (t, tone) = (l.tile(72), l.tone(0.030, 0.060, 0.135));
    Surface::new(l.px, 0.16, 0.0011, |p| {
        let w = weave(t, p, 96, 2, 3);
        let slub = t.fbm(p, [48, 2], 3, 0.6, 1);
        // Kette blau, Schuss weiß. Abgetragen wird, was oben liegt
        let pale = st(0.35, 0.95, w.h) * st(-0.4, 0.5, t.fbm(p, [3; 2], 4, 0.6, 2)) * l.wear;
        let blue = mix(tone * (0.8 + 0.6 * w.rnd + 0.5 * slub), V(0.30, 0.36, 0.44), 0.8 * pale);
        let c = if w.warp { blue } else { V(0.40, 0.41, 0.41) } * (0.40 + 0.65 * w.h);
        Texel::new(c, w.h + 0.03 * w.twist, 0.92)
    })
}
pub fn knit(l: &Look) -> Surface {
    let (t, tone) = (l.tile(73), l.tone(0.34, 0.085, 0.070));
    Surface::new(l.px, 0.24, 0.0050, |p| {
        let q =
            p * Vec2::new(24.0, 32.0) + 0.06 * Vec2::new(t.fbm(p, [12; 2], 3, 0.5, 1), t.fbm(p, [12; 2], 3, 0.5, 2));
        let mut best = (0.0f32, 0.0f32);
        // Jede Masche ist ein V aus zwei Strängen, die in die nächste Reihe greifen
        for row in -1..=1 {
            let j = q.y.floor() + row as f32;
            let (x, y) = (q.x - q.x.floor() - 0.5, q.y - j - 0.5);
            let side = x.abs();
            let centre = 0.10 + 0.26 * st(-0.95, 0.85, -y);
            let d = (side - centre) / 0.20;
            let along = (1.0 - (y / 0.95).powi(2)).max(0.0);
            let h = (1.0 - d * d).max(0.0).sqrt() * (0.55 + 0.45 * along) * along.min(0.4) / 0.4 + 0.10 * (0.5 - y);
            if d.abs() < 1.0 && along > 0.0 && h > best.0 {
                best = (h, ((y * 3.0 + d * 0.8 * x.signum()) * TAU).sin());
            }
        }
        let fuzz = t.fbm(p, [150; 2], 3, 0.65, 3);
        let c = tone * (0.22 + 0.95 * best.0) * (0.95 + 0.16 * best.1 + 0.28 * fuzz);
        Texel::new(c, best.0 + 0.05 * best.1 + 0.08 * fuzz, 0.96)
    })
}
pub fn carpet(l: &Look) -> Surface {
    let (t, tone) = (l.tile(74), l.tone(0.22, 0.060, 0.050));
    Surface::new(l.px, 0.50, 0.0070, |p| {
        let (a, b, id) = t.cells(p, 110, 1);
        let lean = t.fbm(p, [5; 2], 4, 0.55, 2);
        let tuft = (1.0 - a * 1.2).max(0.0);
        let flat = st(-0.1, 0.4, t.fbm(p, [3; 2], 4, 0.6, 3)) * l.wear;
        let c = tone * (0.30 + 0.85 * tuft) * (0.85 + 0.35 * id + 0.35 * lean) * (1.0 - 0.15 * flat);
        Texel::new(c, tuft * (1.0 - 0.5 * flat) + 0.25 * id + 0.08 * (b - a), 0.97)
    })
}
pub fn leather(l: &Look) -> Surface {
    let (t, tone) = (l.tile(75), l.tone(0.155, 0.072, 0.036));
    Surface::new(l.px, 0.40, 0.0014, |p| {
        let q = t.warp(p, 14, 0.012, 1);
        let ((a, b, id), (c, d, _)) = (t.cells(q, 64, 2), t.cells(q, 150, 3));
        let pebble = st(0.0, 0.38, b - a);
        let small = st(0.0, 0.40, d - c);
        let big = t.fbm(p, [4; 2], 5, 0.6, 4);
        let fold = st(0.80, 0.98, t.ridge(t.warp(p, 5, 0.06, 5), [3; 2], 3, 0.45, 6)) * l.wear;
        let rub = st(0.05, 0.5, big) * l.wear * pebble;
        let h = 0.55 * pebble + 0.12 * small + 0.10 * id + 0.12 * big - 0.40 * fold;
        let k = tone * (0.50 + 0.42 * pebble + 0.12 * small) * (0.94 + 0.14 * id + 0.25 * big);
        Texel::new(mix(k, tone * V(2.0, 2.1, 2.3), 0.45 * rub), h, 0.52 - 0.12 * pebble + 0.18 * rub + 0.12 * fold)
    })
}

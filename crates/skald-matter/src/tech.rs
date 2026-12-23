//! Von Maschinen gemacht: Kohlefaser, Gummi, Verkleidungen, Platinen.
use crate::{Look, grid::bond};
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, mix, rnd, st};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

pub fn carbon(l: &Look) -> Surface {
    let (t, tone) = (l.tile(91), l.tone(0.030, 0.031, 0.033));
    Surface::new(l.px, 0.16, 0.0004, |p| {
        // Köper 2/2: Bündel, jedes aus vielen Fasern
        let q = p * 32.0;
        let (i, f) = (q.floor(), q - q.floor() - 0.5);
        let up = (i.x as i32 + i.y as i32).rem_euclid(4) < 2;
        let (side, along) = if up { (f.x, f.y) } else { (f.y, f.x) };
        let fibre = t.fbm(p, if up { [420, 8] } else { [8, 420] }, 2, 0.6, 1);
        let bow = (1.0 - (side * 1.9).powi(2)).max(0.0).sqrt();
        let c = tone * if up { 1.9 } else { 0.75 } * (0.75 + 0.35 * bow + 0.35 * fibre) * (1.0 - 0.25 * along.abs());
        let s = st(0.35, 0.7, t.fbm(p, [5; 2], 5, 0.6, 2)) * l.wear;
        Texel { metal: 0.6, ..Texel::new(c, 0.5 + 0.3 * bow + 0.1 * fibre, 0.22 + 0.10 * fibre + 0.30 * s) }
    })
}
pub fn rubber(l: &Look) -> Surface {
    let (t, tone) = (l.tile(92), l.tone(0.022, 0.022, 0.023));
    Surface::new(l.px, 0.24, 0.0080, |p| {
        // Laufrichtung ist y: zwei Rillen rundum, dazwischen schräge Blöcke
        let x = p.x * 3.0;
        let (rib, fx) = (x.floor(), x - x.floor());
        let lean = if rib as i32 & 1 == 0 { 1.0 } else { -1.0 };
        let y = (p.y * 8.0 + lean * (fx - 0.5) * 0.9 + rib * 0.5).rem_euclid(1.0);
        let groove = st(0.075, 0.055, fx.min(1.0 - fx)).max(st(0.095, 0.065, y.min(1.0 - y)));
        let sipe = st(0.016, 0.008, ((y * 3.0).fract() - 0.5).abs() / 3.0) * st(0.12, 0.16, fx.min(1.0 - fx));
        let fine = t.fbm(p, [120; 2], 3, 0.6, 1);
        let dust = st(-0.1, 0.5, t.fbm(p, [6; 2], 5, 0.6, 2)) * l.wear;
        let c = mix(tone * (1.0 + 0.25 * fine), V(0.15, 0.125, 0.095), 0.55 * dust * (0.4 + 0.6 * groove));
        let deep = 1.0 - 0.45 * l.wear;
        Texel::new(c, 0.9 - 0.85 * deep * groove - 0.35 * deep * sipe * (1.0 - groove) + 0.02 * fine, 0.86)
    })
}
pub fn plastic(l: &Look) -> Surface {
    let (t, tone) = (l.tile(93), l.tone(0.075, 0.078, 0.082));
    Surface::new(l.px, 0.30, 0.0005, |p| {
        let (a, b, id) = t.cells(t.warp(p, 20, 0.006, 1), 110, 2);
        let grain = st(0.0, 0.5, b - a);
        let rub = st(0.05, 0.5, t.fbm(p, [4; 2], 5, 0.6, 3)) * l.wear;
        let c = tone * (0.93 + 0.10 * grain + 0.06 * id);
        Texel::new(c, grain * (1.0 - 0.6 * rub) + 0.1 * id - 0.05 * a, 0.52 - 0.22 * rub)
    })
}
/// Unterteilt eine Platte zufällig weiter, bis `most` Mal. Liefert Nummer und Abstand zum Rand in Metern
fn split(p: Vec2, size: f32, seed: u32, most: u32) -> (u32, f32, Vec2) {
    let (mut lo, mut hi, mut id) = (Vec2::ZERO, Vec2::ONE, seed);
    for k in 0..most {
        let e = hi - lo;
        let r = rnd(id as i32, k as i32, 17);
        // Lange Stücke quer teilen, manche früher in Ruhe lassen
        if k > 2 && r > 0.72 {
            break;
        }
        let at = [0.5, 0.5, 0.375, 0.625, 0.25][(r * 311.0) as usize % 5];
        if e.x >= e.y {
            let x = lo.x + e.x * at;
            if p.x < x { (hi.x, id) = (x, id * 2) } else { (lo.x, id) = (x, id * 2 + 1) }
        } else {
            let y = lo.y + e.y * at;
            if p.y < y { (hi.y, id) = (y, id * 2) } else { (lo.y, id) = (y, id * 2 + 1) }
        }
        id = id.wrapping_mul(2_654_435_761) >> 3;
    }
    let far = (p - lo).min(hi - p);
    (id, far.min_element() * size, far * size)
}
pub fn panels(l: &Look) -> Surface {
    let (t, tone) = (l.tile(94), l.tone(0.40, 0.41, 0.42));
    Surface::new(l.px, 2.0, 0.018, |p| {
        let (id, edge, far) = split(p, 2.0, l.seed.wrapping_add(11), 7);
        let r = |k: u32| rnd(id as i32 & 0xffff, k as i32, 23);
        let seam = st(0.006, 0.003, edge);
        let bevel = st(0.004, 0.018, edge);
        // Schrauben in den Ecken, Lüftungsschlitze in manchen
        let bolt = st(0.0075, 0.0062, (far - 0.030).length()) * st(0.35, 0.36, r(1));
        let slots = if r(2) > 0.80 && edge > 0.035 { st(0.30, 0.42, ((p.y * 80.0).fract() - 0.5).abs()) } else { 1.0 };
        let (big, fine) = (t.fbm(p, [4; 2], 5, 0.6, 1), t.fbm(p, [130; 2], 3, 0.6, 2));
        let chip = st(0.62 - 0.45 * l.wear, 0.66 - 0.45 * l.wear, t.fbm(p, [16; 2], 6, 0.62, 3) + 0.35 * (1.0 - bevel));
        let run = st(0.1, 0.6, t.fbm(p, [26, 2], 5, 0.6, 4)) * l.wear;
        let paint = tone * (0.72 + 0.42 * r(3)) * (1.0 + 0.10 * big) * (1.0 - 0.35 * run);
        let paint = if r(4) > 0.90 { V(0.42, 0.13, 0.02) * (0.9 + 0.2 * big) } else { paint };
        let c = mix(paint, V(0.45, 0.45, 0.46), chip) * (1.0 - 0.8 * seam) * (0.25 + 0.75 * slots);
        let h = 0.45 + 0.30 * r(5) + 0.12 * bevel - 0.5 * seam + 0.12 * bolt - 0.30 * (1.0 - slots) - 0.02 * chip;
        Texel { metal: chip.max(0.35), ..Texel::new(c, h + 0.01 * fine, 0.46 + 0.10 * fine + 0.15 * run - 0.12 * chip) }
    })
}
pub fn circuit(l: &Look) -> Surface {
    let (t, tone) = (l.tile(95), l.tone(0.012, 0.055, 0.032));
    let n = 48;
    Surface::new(l.px, 0.24, 0.0012, |p| {
        let q = p * n as f32;
        let (i, f) = (q.floor().as_ivec2(), q - q.floor() - 0.5);
        // Jede Kante des Gitters trägt vielleicht eine Leitung, meist läuft sie weiter wie die daneben
        let wire = |x: i32, y: i32, s: u32| {
            let (x, y) = (x.rem_euclid(n), y.rem_euclid(n));
            let run = if s == 1 { rnd(x / 6, y, l.seed + 31) } else { rnd(x, y / 6, l.seed + 32) };
            run > 0.55 && rnd(x, y, l.seed + 33 + s) > 0.12
        };
        let (e, w) = (wire(i.x, i.y, 1), wire(i.x - 1, i.y, 1));
        let (s, o) = (wire(i.x, i.y, 2), wire(i.x, i.y - 1, 2));
        let arm = |on: bool, a: f32, b: f32| if on && a > -0.1 { st(0.13, 0.10, b.abs()) } else { 0.0 };
        let line = arm(e, f.x, f.y).max(arm(w, -f.x, f.y)).max(arm(s, f.y, f.x)).max(arm(o, -f.y, f.x));
        let ends = [e, w, s, o].iter().filter(|x| **x).count();
        let r = f.length();
        let pad = if ends == 1 { st(0.34, 0.30, r) } else { 0.0 };
        let hole = if ends == 1 { st(0.15, 0.12, r) } else { 0.0 };
        // Bauteile
        let b = bond(p, [6, 6], 0.0, 0.24);
        let half = Vec2::new(0.10 + 0.22 * b.rnd(1), 0.08 + 0.20 * b.rnd(2));
        let d = (b.at - 0.5).abs() - half;
        let chip = if b.rnd(3) > 0.62 { st(0.012, 0.0, d.max_element()) } else { 0.0 };
        let copper = line.max(pad) * (1.0 - chip);
        let c = mix(tone * (0.9 + 0.2 * t.fbm(p, [60; 2], 3, 0.6, 1)), tone * 2.6, line);
        let c = mix(c, V(0.72, 0.60, 0.34), pad * (1.0 - hole));
        let c = mix(c * (1.0 - 0.9 * hole), V(0.016, 0.016, 0.018), chip);
        let live = (rnd(i.x / 6, i.y / 6, l.seed + 40) > 0.72) as u32 as f32;
        Texel {
            metal: pad * (1.0 - hole) * (1.0 - chip),
            mask: line * live * (1.0 - chip) * (1.0 - pad),
            ..Texel::new(c, 0.25 + 0.10 * copper - 0.2 * hole + 0.6 * chip, 0.34 + 0.2 * chip)
        }
    })
}
pub fn hazard(l: &Look) -> Surface {
    let (t, tone) = (l.tile(96), l.tone(0.78, 0.46, 0.02));
    Surface::new(l.px, 1.0, 0.0016, |p| {
        let q = t.warp(p, 12, 0.0008, 1);
        let x = ((q.x + q.y) * 4.0).rem_euclid(1.0);
        let dark = st(0.0, 0.006, x) * st(0.506, 0.5, x);
        let (big, fine) = (t.fbm(p, [4; 2], 6, 0.6, 2), t.fbm(p, [90; 2], 4, 0.62, 3));
        let k = t.fbm(t.warp(p, 20, 0.008, 4), [7; 2], 6, 0.62, 5) + 0.2 * fine;
        let gone = st(0.60 - 0.62 * l.wear, 0.62 - 0.62 * l.wear, k);
        let c = mix(tone, V(0.018, 0.018, 0.018), dark) * (1.0 + 0.10 * big);
        let dirt = st(0.0, 0.6, big) * l.wear;
        let base = V(0.17, 0.165, 0.16) * (1.0 + 0.4 * fine);
        Texel::new(mix(c * (1.0 - 0.4 * dirt), base, gone), 0.7 + 0.08 * fine - 0.35 * gone, 0.48 + 0.35 * gone)
    })
}
pub fn foam(l: &Look) -> Surface {
    let (t, tone) = (l.tile(97), l.tone(0.034, 0.035, 0.038));
    Surface::new(l.px, 0.50, 0.050, |p| {
        let q = (p * 10.0).fract() - 0.5;
        let top = 1.0 - 2.0 * q.x.abs().max(q.y.abs());
        let (a, _, id) = t.cells(p, 220, 1);
        let pore = st(0.35, 0.15, a) * st(0.3, 0.5, id);
        Texel::new(tone * (0.55 + 0.75 * top) * (1.0 - 0.6 * pore), 0.92 * top - 0.03 * pore, 0.97)
    })
}

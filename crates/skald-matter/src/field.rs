//! Acker und was darauf wächst oder liegt: Erde, Furchen, Getreide, Stoppeln, Stroh, Laub. Reihen laufen durchs Bild von
//! oben nach unten, auf dem Boden also längs z.
use crate::Look;
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, rnd, st};
use std::f32::consts::TAU;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Ein Stück, das irgendwo liegt: Ort darauf längs und quer, je -1 bis 1, und zwei Zufallszahlen
pub(super) struct Bit {
    pub u: f32,
    pub v: f32,
    pub id: f32,
    pub more: f32,
}
/// Halme und Blätter: `n` mal `n` Stücke auf der Kachel. `half`: halbe Länge und Breite in Kachelkanten durch `n`,
/// höchstens 1. `aim`: Richtung und wie weit sie streut, in Umdrehungen
pub(super) fn strewn(t: Tile, p: Vec2, n: i32, s: u32, half: Vec2, aim: (f32, f32), mut f: impl FnMut(Bit)) {
    let q = p * n as f32;
    let (cx, cy) = (q.x.floor() as i32, q.y.floor() as i32);
    let s = t.0.wrapping_mul(131).wrapping_add(s * 17);
    for j in cy - 1..=cy + 1 {
        for i in cx - 1..=cx + 1 {
            let r = |k: u32| rnd(i.rem_euclid(n), j.rem_euclid(n), s.wrapping_add(k));
            let d = q - Vec2::new(i as f32 + r(0), j as f32 + r(1));
            let (sin, cos) = ((aim.0 + (r(2) - 0.5) * aim.1) * TAU).sin_cos();
            let (u, v) = ((d.x * cos + d.y * sin) / half.x, (d.y * cos - d.x * sin) / half.y);
            if u.abs() < 1.0 && v.abs() < 1.0 {
                f(Bit { u, v, id: r(3), more: r(4) });
            }
        }
    }
}
/// Krume: Klumpen in drei Größen, dazwischen Feines. Höhe 0 bis 1 und Zufall des Klumpens
pub(super) fn crumbs(t: Tile, p: Vec2, n: i32, s: u32) -> (f32, f32) {
    let q = t.warp(p, n / 2, 0.25 / n as f32, s);
    let (mut h, mut id) = (0.16 + 0.10 * t.fbm(p, [n * 5; 2], 3, 0.6, s + 1), 0.5);
    for (k, (f, keep, top)) in [(n * 4, 0.25, 0.42), (n * 2, 0.45, 0.68), (n, 0.62, 1.0)].into_iter().enumerate() {
        let (a, b, r) = t.cells(q + 0.017 * k as f32, f, s + 2 + k as u32);
        if r > keep {
            let round = st(0.0, 0.5, b - a) * (1.0 - 0.45 * a * a);
            let up = top * round * (0.55 + 0.45 * (r * 17.0 % 1.0));
            if up > h {
                (h, id) = (up, r * 41.0 % 1.0);
            }
        }
    }
    (h, id)
}
/// Farbe der Krume: oben trocken und hell, unten feucht und dunkel
pub(super) fn loam(t: Tile, p: Vec2, tone: Vec3, h: f32, id: f32) -> Vec3 {
    let (fine, big) = (t.fbm(p, [120; 2], 3, 0.6, 71), t.fbm(p, [3; 2], 4, 0.55, 72));
    tone * (0.42 + 0.85 * h) * (0.86 + 0.28 * id) * (1.0 + 0.22 * fine + 0.22 * big)
}

pub fn earth(l: &Look) -> Surface {
    let (t, tone) = (l.tile(101), l.tone(0.150, 0.098, 0.060));
    Surface::new(l.px, 2.0, 0.060, |p| {
        let big = t.fbm(p, [3; 2], 4, 0.55, 1);
        let (h, id) = crumbs(t, p, 22, 2);
        // Einzelne Steinchen
        let (a, b, r) = t.cells(p, 46, 20);
        let stone = st(0.05, 0.3, b - a) * st(0.955, 0.965, r);
        let c = mix(loam(t, p, tone, h, id), V(0.30, 0.28, 0.25) * (0.7 + 0.5 * (r * 53.0 % 1.0)), stone);
        Texel::new(c, 0.55 * h.max(0.7 * stone) + 0.45 * (0.5 + 0.5 * big), 0.95 - 0.12 * stone)
    })
}
/// Frisch gepflügt: Schollen, zur Seite gewendet. Abgenutzt = vom Regen verschlämmt
pub fn furrows(l: &Look) -> Surface {
    let (t, tone) = (l.tile(102), l.tone(0.135, 0.086, 0.052));
    Surface::new(l.px, 3.0, 0.170, |p| {
        let x = p.x * 8.0 + 0.16 * t.fbm(p, [6, 4], 4, 0.55, 1);
        let (i, f) = (x.floor(), x - x.floor());
        // Steil auf der einen, flach auf der anderen Seite
        let slice = st(0.0, 0.34, f) * st(1.0, 0.42, f);
        let own = rnd((i as i32).rem_euclid(8), 5, 31);
        // Jede Reihe bricht an anderen Stellen in Schollen
        let broken = t.ridge(p + Vec2::new(0.0, own), [10, 7], 4, 0.55, 3);
        let (h, id) = crumbs(t, p, 26, 4);
        let clod = 0.30 * h + 0.14 * broken * slice;
        let y = 0.55 * slice * (0.85 + 0.3 * own) + clod * (1.0 - 0.55 * l.wear);
        let smear = l.wear * st(0.35, 0.05, slice);
        let c = loam(t, p, tone, (0.25 * h + 0.75 * slice).min(1.0), id);
        Texel::new(mix(c, tone * 0.62, 0.7 * smear), y, 0.95 - 0.22 * smear)
    })
}
/// Reifes Getreide von oben: Ähren in Reihen, dazwischen geht es tief hinab
pub fn grain(l: &Look) -> Surface {
    let (t, tone) = (l.tile(103), l.tone(0.56, 0.385, 0.135));
    Surface::new(l.px, 1.5, 0.200, |p| {
        let row = 0.5 - 0.5 * ((p.x * 12.0 + 0.25 * t.fbm(p, [6, 5], 3, 0.5, 1)) * TAU).cos();
        let lie = 0.25 + 0.05 * t.fbm(p, [2; 2], 3, 0.5, 2);
        let deep = 0.10 + 0.16 * row + 0.05 * t.fbm(p, [90, 8], 3, 0.6, 3);
        let (mut h, mut c) = (deep, tone * V(0.34, 0.36, 0.30) * (0.4 + 1.6 * deep));
        // Unten Blätter und Halme, oben Ähren mit Grannen
        for k in 0..4 {
            strewn(t, p, 15, 10 + k, Vec2::new(0.98, 0.05), (lie, 0.16), |b| {
                let y = 0.22 + 0.24 * b.more - 0.10 * b.u * b.u + 0.03 * (1.0 - b.v * b.v);
                if y > h {
                    let dry = mix(V(0.75, 0.95, 0.55), V(1.05, 1.0, 0.9), b.id);
                    (h, c) = (y, tone * dry * (0.42 + 0.35 * b.more) * (1.0 - 0.35 * b.v * b.v));
                }
            });
        }
        for k in 0..5 {
            strewn(t, p, 17, 30 + k, Vec2::new(0.62, 0.105), (lie, 0.13), |b| {
                let body = (1.0 - b.u.abs().powi(3)) * (1.0 - b.v * b.v).sqrt();
                // Körner sitzen in Zeilen schräg nach oben
                let seed = 0.5 + 0.5 * ((b.u * 6.5 + b.v.abs() * 0.8) * TAU).sin();
                let y = 0.46 + 0.36 * b.more + 0.12 * body + 0.035 * seed;
                if body > 0.28 && y > h {
                    let own = mix(V(0.88, 0.84, 0.70), V(1.12, 1.06, 0.98), b.id);
                    (h, c) = (y, tone * own * (0.52 + 0.42 * body + 0.20 * seed) * (0.75 + 0.35 * b.more));
                }
            });
            strewn(t, p, 17, 50 + k, Vec2::new(0.85, 0.012), (lie, 0.20), |b| {
                let y = 0.50 + 0.42 * b.more - 0.08 * b.u;
                if y > h {
                    (h, c) = (y, tone * 1.18 * (0.8 + 0.3 * b.id));
                }
            });
        }
        Texel::new(c, h, 0.86)
    })
}
/// Junge Saat in Reihen auf Erde. Abgenutzt = lückig
pub fn sprouts(l: &Look) -> Surface {
    let (t, tone) = (l.tile(104), l.tone(0.105, 0.225, 0.045));
    let soil = V(0.140, 0.094, 0.058);
    Surface::new(l.px, 1.6, 0.110, |p| {
        let (e, id) = crumbs(t, p, 20, 2);
        let x = p.x * 10.0 + 0.12 * t.fbm(p, [5, 6], 3, 0.5, 1);
        let mid = (x - x.floor() - 0.5).abs() * 2.0;
        let thin = st(-0.55 + 0.75 * l.wear, 0.05 + 0.3 * l.wear, t.fbm(p, [6; 2], 4, 0.6, 5) + 0.35);
        let (mut h, mut c) = (0.22 * e, loam(t, p, soil, e, id));
        for k in 0..6 {
            strewn(t, p, 24, 10 + k, Vec2::new(0.95, 0.10), (0.25, 0.75), |b| {
                // Ein Blatt läuft spitz zu und biegt sich an den Enden nach unten
                let wide = (1.0 - b.u * b.u).max(0.0).sqrt();
                let y = 0.34 + 0.52 * b.more - 0.26 * b.u * b.u - 0.25 * mid;
                if b.v.abs() < wide && b.id < thin * (1.35 - mid) && y > h {
                    let rib = 1.0 - 0.28 * st(0.22, 0.0, b.v.abs());
                    let own = mix(V(0.75, 0.82, 0.8), V(1.35, 1.18, 0.9), b.more);
                    (h, c) = (y, tone * own * rib * (0.55 + 0.6 * y));
                }
            });
        }
        Texel::new(c, h, 0.80)
    })
}
/// Abgeerntet: geschnittene Halme in Reihen, dazwischen Stroh auf Erde
pub fn stubble(l: &Look) -> Surface {
    let (t, tone) = (l.tile(105), l.tone(0.50, 0.37, 0.175));
    let soil = V(0.155, 0.108, 0.070);
    Surface::new(l.px, 1.5, 0.110, |p| {
        let (e, id) = crumbs(t, p, 20, 2);
        let (mut h, mut c) = (0.26 * e, loam(t, p, soil, e, id));
        for k in 0..4 {
            strewn(t, p, 9, 10 + k, Vec2::new(0.9, 0.022), (0.25, 1.0), |b| {
                let y = 0.24 + 0.22 * b.more + 0.03 * (1.0 - b.v * b.v);
                if b.id > 0.35 * l.wear && y > h {
                    (h, c) = (y, tone * (0.55 + 0.45 * b.id) * (1.0 - 0.4 * b.v * b.v));
                }
            });
        }
        // Halme stehen dicht in der Reihe, oben sieht man hinein
        let x = p.x * 12.0 + 0.10 * t.fbm(p, [5, 9], 3, 0.5, 1);
        let mid = (x - x.floor() - 0.5).abs() * 2.0;
        let (a, _, r) = t.cells(p, 150, 40);
        if mid < 0.42 && r > 0.25 + mid && a < 0.42 {
            let hole = st(0.22, 0.14, a);
            h = 0.62 + 0.38 * (r * 29.0 % 1.0) - 0.30 * hole;
            c = tone * (0.75 + 0.45 * (r * 7.0 % 1.0)) * (1.0 - 0.72 * hole);
        }
        Texel::new(c, h, 0.90)
    })
}
pub fn straw(l: &Look) -> Surface {
    let (t, tone) = (l.tile(106), l.tone(0.55, 0.405, 0.185));
    Surface::new(l.px, 1.0, 0.060, |p| {
        let deep = 0.06 + 0.05 * t.fbm(p, [60; 2], 3, 0.6, 1);
        let (mut h, mut c) = (deep, tone * 0.16);
        for k in 0..9 {
            strewn(t, p, 8, 10 + k, Vec2::new(0.97, 0.030), (0.0, 1.0), |b| {
                let round = (1.0 - b.v * b.v).sqrt();
                let y = 0.10 * k as f32 + 0.16 * b.more + 0.09 * round;
                if y > h {
                    // Alt wird es grau, Knoten bleiben dunkel
                    let old = mix(V(1.0, 1.0, 1.0), V(0.70, 0.78, 0.95), l.wear * b.id);
                    let knot = 1.0 - 0.35 * st(0.05, 0.02, (b.u - 0.7 * (b.more - 0.5)).abs());
                    let shade = (0.38 + 0.075 * k as f32) * (0.55 + 0.5 * round);
                    (h, c) = (y, tone * old * knot * shade * (0.85 + 0.4 * b.id));
                }
            });
        }
        Texel::new(c, h, 0.74)
    })
}
/// Laub unter Bäumen. Abgenutzt = vermodert
pub fn leaves(l: &Look) -> Surface {
    let (t, tone) = (l.tile(107), l.tone(0.235, 0.115, 0.045));
    let soil = V(0.085, 0.058, 0.038);
    Surface::new(l.px, 1.4, 0.055, |p| {
        let (e, id) = crumbs(t, p, 20, 2);
        let (mut h, mut c) = (0.20 * e, loam(t, p, soil, e, id));
        for k in 0..7 {
            strewn(t, p, 13, 10 + k, Vec2::new(0.78, 0.40), (0.0, 1.0), |b| {
                // Umriss: vorn spitz, hinten rund, am Rand gezackt
                let s = b.u * 0.5 + 0.5;
                let wide = (s.sqrt() * (1.0 - s) * 2.4).min(1.0) * (0.92 + 0.08 * (b.u * 38.0).sin());
                let (rim, stem) = (b.v.abs() / wide.max(0.02), st(0.05, 0.02, b.v.abs()));
                if rim >= 1.0 && !(b.u < -0.8 && stem > 0.5) {
                    return;
                }
                let curl = 0.10 * b.id * rim * rim + 0.07 * b.u * (b.more - 0.5);
                let y = 0.22 + 0.09 * k as f32 + 0.10 * b.more + curl;
                if y > h {
                    let vein = 0.5 + 0.5 * ((b.u * 5.0 - b.v.abs() * 1.6) * TAU).cos();
                    let kind = mix(V(0.55, 0.55, 0.62), V(1.75, 1.45, 0.80), b.more);
                    let kind = mix(kind, V(1.5, 0.75, 0.45), st(0.7, 0.95, b.id));
                    let rot = 1.0 - 0.6 * l.wear * st(-0.1, 0.4, t.fbm(p, [18; 2], 4, 0.6, 60));
                    let shade = 0.55 + 0.07 * k as f32;
                    (h, c) = (y, tone * kind * rot * shade * (0.90 + 0.14 * vein + 0.30 * stem));
                }
            });
        }
        Texel::new(c, h, 0.78)
    })
}

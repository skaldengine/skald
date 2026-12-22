//! Sternmoos von oben: Rosetten aus spitzen Blättchen in mehreren Lagen übereinander.
use super::{
    noise::{Tile, rnd, st},
    surface::{Texel, mix},
};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

pub(super) fn moss(t: Tile, p: Vec2) -> Texel {
    let pad = t.fbm(p, [4; 2], 4, 0.5, 1);
    // Das höchste Blättchen an dieser Stelle: Höhe und Farbe
    let mut best = (-1.0f32, Vec3::new(0.012, 0.016, 0.006));
    for (layer, f) in (0u32..).zip([26, 31, 37, 34, 29]) {
        let q = p * f as f32 + 0.37 * layer as f32;
        let (i, j) = (q.x.floor() as i32, q.y.floor() as i32);
        for y in j - 1..=j + 1 {
            for x in i - 1..=i + 1 {
                let cell = Cell { x: x.rem_euclid(f), y: y.rem_euclid(f), layer };
                let middle = Vec2::new(x as f32 + cell.rnd(0), y as f32 + cell.rnd(1));
                rosette(&cell, q - middle, &mut best);
            }
        }
    }
    let deep = st(0.15, 1.05, best.0);
    Texel::new(best.1 * (0.12 + 0.88 * deep * deep), best.0.max(-0.1) + 0.55 * pad, 0.92 - 0.22 * deep)
}

/// Platz für eine Rosette. Aus ihm folgen alle ihre Zufallswerte, so kachelt das Bild.
struct Cell {
    x: i32,
    y: i32,
    layer: u32,
}
impl Cell {
    fn seed(&self) -> u32 {
        400 + self.layer * 20
    }
    fn rnd(&self, k: u32) -> f32 {
        rnd(self.x, self.y, self.seed() + k)
    }
}

/// Eine Rosette aus zwei Ringen von Blättchen. `d`: Abstand zu ihrer Mitte. Höhere Blättchen ersetzen `best`.
fn rosette(cell: &Cell, mut d: Vec2, best: &mut (f32, Vec3)) {
    let v = Vec3::new;
    let r = |k: u32| cell.rnd(k);
    let big = 0.55 + 0.45 * r(2);
    // Rosetten stehen schief: auf einer Seite sieht man die Blätter verkürzt
    let tilt = Vec2::new(r(3) - 0.5, r(4) - 0.5) * 0.7;
    d += tilt * d.dot(tilt) * 0.8;
    let len = d.length() / big;
    if len > 1.0 {
        return;
    }
    let n = 7.0 + (r(5) * 6.0).floor();
    let a = (d.y.atan2(d.x) / TAU + r(6)) * n;
    for ring in 0..2 {
        let a = a + 0.5 * ring as f32;
        let k = a.round();
        let id = rnd(k.rem_euclid(n) as i32, cell.x * 131 + cell.y, cell.seed() + 9 + ring);
        let long = (1.0 - 0.38 * ring as f32) * (0.72 + 0.28 * id);
        let u = len / long;
        if u > 1.0 {
            continue;
        }
        let side = (a - k + (id - 0.5) * 0.25 * u) / n * TAU * len;
        let half = 0.135 * (u.powf(0.55) * (1.0 - u).powf(0.6)) * 1.9 + 0.012;
        let e = side.abs() / half;
        if e > 1.0 {
            continue;
        }
        let h = 0.17 * cell.layer as f32 + 0.30 * r(7) + 0.10 * ring as f32 + 0.30 * (1.0 - u * u) - 0.09 * e * e
            + 0.05 * tilt.dot(d);
        if h > best.0 {
            let young = (1.0 - u) * 0.55 + 0.35 * r(8) + 0.12 * cell.layer as f32;
            let col = mix(v(0.030, 0.046, 0.010), v(0.215, 0.250, 0.050), young)
                * (0.80 + 0.35 * id)
                * (1.0 - 0.30 * (1.0 - e).powi(6));
            let dry = if r(10) > 0.93 { 0.7 } else { st(0.86, 1.0, u) * 0.4 };
            *best = (h, mix(col, v(0.20, 0.13, 0.045), dry));
        }
    }
}

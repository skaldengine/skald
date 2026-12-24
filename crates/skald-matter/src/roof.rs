//! Dächer: Biberschwanz, Schindeln, Reet, Dachpappe. Der First liegt oben im Bild.
use crate::{
    Look,
    field::strewn,
    grid::{bond, uneven},
    wood::grain,
};
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, mix, rnd, st};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Biberschwanz: flache Ziegel mit rundem Ende, jede Reihe um einen halben versetzt
pub fn roof_plain(l: &Look) -> Surface {
    let (t, tone) = (l.tile(131), l.tone(0.29, 0.105, 0.060));
    Surface::new(l.px, 1.8, 0.030, |p| {
        let q = t.warp(p, 9, 0.0020, 1);
        let (big, fine) = (t.fbm(p, [6; 2], 5, 0.6, 2), t.fbm(p, [110; 2], 4, 0.6, 3));
        let (mut b, mut y) = (bond(q, [10, 12], 0.5, 1.8), 0.0);
        // Unter dem Bogen schaut schon der Ziegel der nächsten Reihe heraus
        let x = (b.at.x - 0.5) * 2.0;
        let arc = 0.98 - 0.42 * x * x - 0.05 * b.rnd(1) - 0.02 * fine;
        let over = b.at.y - arc;
        if over > 0.0 {
            b = bond(q + Vec2::new(0.0, 1.0 / 12.0), [10, 12], 0.5, 1.8);
            y = -1.0;
        }
        let y = y + b.at.y;
        let gap = st(0.0035, 0.0012, b.at.x.min(1.0 - b.at.x) * 0.18);
        // Direkt unter der Kante des oberen liegt Schatten und Schmutz
        let shadow = if over > 0.0 { st(0.22, 0.0, over) } else { 0.0 };
        let fire = b.rnd(2);
        let c = mix(tone * V(0.62, 0.55, 0.62), tone * V(1.32, 1.50, 1.45), fire + 0.4 * big);
        let c = mix(c, V(0.060, 0.050, 0.048), 0.7 * st(0.88, 0.96, b.rnd(3)));
        let pit = st(0.30, 0.55, t.fbm(p, [60; 2], 3, 0.55, 4));
        let c = c * (1.0 + 0.26 * fine) * (1.0 - 0.35 * pit) * (1.0 - 0.45 * shadow) * (1.0 - 0.7 * gap);
        // Flechten in runden Flecken, Moos in den Winkeln
        let ((a, _, id), damp) = (t.cells(t.warp(p, 40, 0.006, 5), 24, 6), t.fbm(p, [7; 2], 5, 0.62, 7));
        let lichen = st(0.34 * id, 0.24 * id, a) * st(0.55, 0.65, id + 0.3 * damp) * l.wear;
        let moss = st(0.15, 0.55, damp + 0.45 * shadow + 0.25 * gap) * l.wear;
        let c = mix(mix(c, V(0.36, 0.37, 0.29), 0.75 * lichen), V(0.085, 0.105, 0.035) * (1.0 + fine), 0.9 * moss);
        let tilt = (b.rnd(4) - 0.5) * (b.at.x - 0.5);
        let h = 0.28 + 0.42 * y + 0.10 * (b.rnd(5) - 0.5) + 0.10 * tilt + 0.03 * fine - 0.05 * pit - 0.25 * gap;
        Texel::new(c, h + 0.10 * moss, 0.86 + 0.10 * moss)
    })
}
/// Gespaltene Holzschindeln, verschieden breit und verschieden lang, silbergrau
pub fn shakes(l: &Look) -> Surface {
    let (t, tone) = (l.tile(132), l.tone(0.30, 0.185, 0.105));
    let rows = 10;
    Surface::new(l.px, 2.0, 0.036, |p| {
        let row = (p.y * rows as f32).floor() as i32;
        let of = |row: i32| {
            let (i, at, wide) = uneven(p.x, 16, row.rem_euclid(rows), 1);
            let r = move |k: u32| rnd(i, row.rem_euclid(rows), l.seed.wrapping_mul(13).wrapping_add(300 + k));
            (at, wide, r)
        };
        let ragged = 0.03 * t.fbm(p, [150, 5], 2, 0.6, 2);
        let (mut at, mut wide, mut r) = of(row);
        let mut y = p.y * rows as f32 - row as f32;
        let mut shadow = 0.0;
        let end = 1.0 - 0.24 * r(1) + ragged;
        if y > end {
            shadow = st(0.20, 0.0, y - end);
            (at, wide, r) = of(row + 1);
            y -= 1.0;
        }
        let gap = st(0.0055, 0.0015, at.min(1.0 - at) * wide * 2.0 / 16.0);
        let (late, fibre, pore) = grain(t, p, 130, r(2));
        let split = st(0.90, 0.98, t.ridge(p + Vec2::new(r(3), 0.0), [44, 3], 2, 0.4, 3)) * (0.3 + 0.7 * l.wear);
        let grey = st(-0.6, 0.4, t.fbm(p, [6, 3], 5, 0.6, 4) + 1.3 * l.wear - 0.5 + 0.4 * (r(4) - 0.5));
        let fresh = tone * (0.7 + 0.6 * r(5)) * (1.15 - 0.40 * late + 0.22 * fibre);
        let old = V(0.250, 0.238, 0.218) * (0.62 + 0.65 * r(6)) * (1.10 - 0.25 * late + 0.42 * fibre);
        let c = mix(fresh, old, 0.95 * grey) * (1.0 - 0.35 * pore) * (1.0 - 0.75 * gap.max(split));
        let moss = st(0.20, 0.55, t.fbm(p, [9; 2], 5, 0.62, 5) + 0.35 * shadow + 0.2 * gap) * l.wear;
        let c = mix(c * (1.0 - 0.50 * shadow), V(0.080, 0.100, 0.035) * (1.0 + 0.6 * fibre), 0.85 * moss);
        let lean = (r(7) - 0.5) * (at - 0.5);
        let h = 0.26 + 0.44 * y + 0.16 * (r(8) - 0.5) + 0.14 * lean + 0.05 * late + 0.06 * fibre;
        Texel::new(c, h - 0.30 * gap - 0.14 * split + 0.07 * moss, 0.88)
    })
}
/// Reet: Halme laufen zur Traufe, in Lagen übereinander gebunden
pub fn thatch(l: &Look) -> Surface {
    let (t, tone) = (l.tile(133), l.tone(0.33, 0.250, 0.145));
    Surface::new(l.px, 2.0, 0.060, |p| {
        // Lagen, deren Unterkante ausfranst
        let y = p.y * 5.0 + 0.30 * t.fbm(p, [5, 2], 4, 0.6, 1) + 0.16 * t.fbm(p, [90, 5], 2, 0.6, 2);
        let layer = y - y.floor();
        let lip = st(1.0, 0.90, layer);
        let (bunch, fibre) = (t.fbm(p, [26, 4], 4, 0.6, 3), t.fbm(p, [240, 12], 3, 0.62, 4));
        let base = 0.20 + 0.34 * layer * lip + 0.14 * bunch;
        let (mut h, mut c) = (base + 0.04 * fibre, tone * (0.55 + 0.5 * fibre + 0.4 * bunch) * (0.45 + 0.55 * lip));
        for k in 0..5 {
            strewn(t, p, 26, 10 + k, Vec2::new(0.98, 0.055), (0.25, 0.055), |b| {
                let round = (1.0 - b.v * b.v).sqrt();
                let up = base + 0.05 + 0.15 * b.more + 0.05 * round - 0.05 * b.u * b.u;
                if up > h {
                    let own = mix(V(0.72, 0.74, 0.78), V(1.30, 1.20, 1.00), b.id);
                    (h, c) = (up, tone * own * (0.50 + 0.45 * round + 0.35 * b.more));
                }
            });
        }
        // Alt: grau, und unten in jeder Lage grün
        let grey = st(-0.4, 0.4, t.fbm(p, [4; 2], 5, 0.6, 5) + 1.1 * l.wear - 0.5);
        let light = c.dot(V(0.3, 0.6, 0.1));
        let c = mix(c, V(1.05, 1.0, 0.92) * light, 0.75 * grey);
        let moss = st(0.25, 0.55, t.fbm(p, [6; 2], 6, 0.62, 6) + 0.15 * layer) * l.wear;
        let green = V(0.095, 0.120, 0.035) * (1.0 + 0.8 * t.fbm(p, [150; 2], 3, 0.6, 7));
        Texel::new(mix(c, green, 0.9 * moss), h + 0.12 * moss, 0.94)
    })
}
/// Dachpappe in Bahnen, besandet, an der Naht quillt Bitumen heraus
pub fn roof_felt(l: &Look) -> Surface {
    let (t, tone) = (l.tile(134), l.tone(0.115, 0.118, 0.120));
    Surface::new(l.px, 2.0, 0.009, |p| {
        let x = p.x * 2.0 + 0.012 * t.fbm(p, [1, 5], 4, 0.55, 1);
        let (sheet, f) = (x.floor() as i32, x - x.floor());
        let r = rnd(sheet.rem_euclid(2), 4, 71);
        let (big, mid) = (t.fbm(p, [4; 2], 5, 0.58, 2), t.fbm(p, [24; 2], 4, 0.6, 3));
        let ((a, _, id), fine) = (t.cells(p, 250, 4), t.fbm(p, [200; 2], 2, 0.6, 5));
        // Falten und Blasen aus der Sonne
        let fold = st(0.72, 0.98, t.ridge(t.warp(p, 4, 0.06, 6), [2, 5], 3, 0.45, 7)) * l.wear;
        let (d, _, k) = t.cells(t.warp(p, 6, 0.03, 8), 5, 9);
        let blister = (1.0 - (d / 0.28).powi(2)).max(0.0).powi(2) * st(0.55, 0.60, k) * l.wear;
        // Wo der Sand fehlt, liegt glattes Bitumen frei
        let bald = st(0.30, 0.55, t.fbm(p, [7; 2], 6, 0.6, 10) + 0.25 * fold + 0.3 * blister) * l.wear;
        let ooze = st(0.030 + 0.020 * mid, 0.012, f) * st(-0.2, 0.2, t.fbm(p, [3, 16], 3, 0.6, 11));
        let bare = bald.max(ooze);
        let own = mix(V(0.75, 0.78, 0.82), V(1.45, 1.40, 1.32), id);
        let sand = tone * own * (0.9 + 0.2 * r + 0.25 * big + 0.15 * mid) * (1.0 - 0.35 * st(0.3, 0.7, a));
        let c = mix(sand, V(0.020, 0.020, 0.022) * (1.0 + 0.4 * fine), 0.88 * bare);
        // Die rechte Bahn liegt mit ihrem Rand auf der linken
        let lap = 0.22 * st(0.004, 0.010, f) * st(0.16, 0.10, f);
        let h = 0.35 + lap + 0.10 * big + 0.24 * fold + 0.34 * blister + 0.05 * (1.0 - a) * (1.0 - bare) + 0.07 * ooze;
        Texel::new(c, h, 0.93 - 0.45 * bare)
    })
}

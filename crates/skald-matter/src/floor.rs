//! Straßen und Böden.
use crate::{
    Look,
    grid::{bond, hexagons},
};
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, st};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

fn road(t: Tile, p: Vec2, l: &Look, tone: Vec3) -> Texel {
    let (a, b, id) = t.cells(p, 190, 51);
    let (c, d, id2) = t.cells(p, 90, 52);
    let (big, fine) = (t.fbm(p, [3; 2], 6, 0.6, 53), t.fbm(p, [200; 2], 2, 0.6, 54));
    // Steine liegen im Bitumen, der Verkehr schleift ihre Köpfe blank
    let small = st(0.06, 0.30, b - a) * st(0.25, 0.45, id);
    let large = st(0.05, 0.25, d - c) * st(0.55, 0.62, id2);
    let on = small.max(large);
    let k = if large > small { id2 * 9.7 % 1.0 } else { id * 7.7 % 1.0 };
    let stone = tone * mix(V(1.5, 1.5, 1.55), V(4.4, 4.2, 3.9), k * (0.35 + 0.65 * l.wear));
    let c = mix(tone * 0.55, stone, on * (0.35 + 0.55 * l.wear)) * (1.0 + 0.22 * big + 0.12 * fine);
    let h = 0.35 + on * (0.35 + 0.25 * k) + 0.10 * fine + 0.12 * big;
    Texel::new(c, h, 0.92 - 0.14 * on * l.wear)
}
pub fn asphalt(l: &Look) -> Surface {
    let (t, tone) = (l.tile(41), l.tone(0.036, 0.036, 0.038));
    Surface::new(l.px, 1.6, 0.007, |p| road(t, p, l, tone))
}
pub fn asphalt_cracked(l: &Look) -> Surface {
    let (t, tone) = (l.tile(42), l.tone(0.050, 0.050, 0.051));
    Surface::new(l.px, 4.0, 0.016, |p| {
        let r = road(t, p * 2.0, l, tone);
        let q = t.warp(t.warp(p, 4, 0.05, 1), 26, 0.008, 2);
        let (a, b, _) = t.cells(q, 9, 3);
        let (c, d, _) = t.cells(q, 25, 4);
        // Netzrisse nur dort, wo der Grund nachgibt
        let weak = st(0.12 - 0.3 * l.wear, 0.32, t.fbm(p, [3; 2], 4, 0.55, 5));
        let crack = st(0.030, 0.008, b - a).max(st(0.045, 0.012, d - c) * weak) * st(0.0, 0.3, l.wear + 0.1 * weak);
        // Ein geflickter Streifen aus frischem Bitumen
        let patch = st(0.012, 0.008, (t.fbm(t.warp(p, 5, 0.03, 6), [2; 2], 2, 0.4, 7) - 0.02).abs()) * weak;
        let c = mix(r.col * (1.0 - 0.25 * weak), V(0.013, 0.013, 0.014), (crack * 0.9).max(patch * 0.85));
        Texel::new(c, r.h * 0.4 + 0.45 - 0.75 * crack + 0.10 * patch - 0.12 * weak, r.rough - 0.35 * patch)
    })
}
pub fn paving(l: &Look) -> Surface {
    let (t, tone) = (l.tile(43), l.tone(0.33, 0.32, 0.30));
    Surface::new(l.px, 2.0, 0.016, |p| {
        let b = bond(p, [4, 4], 0.0, 2.0);
        let (big, fine) = (t.fbm(p, [4; 2], 5, 0.6, 1), t.fbm(p, [160; 2], 3, 0.6, 2));
        let broken = st(0.32, 0.55, t.fbm(p, [18; 2], 4, 0.6, 3)) * l.wear;
        let on = st(0.004, 0.011, b.edge + 0.0015 * fine - 0.02 * broken);
        let gum = st(0.13, 0.10, t.cells(p, 11, 4).0) * st(0.75, 0.8, t.cells(p, 11, 4).2) * l.wear;
        let c = tone * (0.82 + 0.3 * b.rnd(1) + 0.18 * big + 0.16 * fine) * (1.0 - 0.45 * gum);
        let soil = mix(V(0.07, 0.055, 0.038), V(0.09, 0.11, 0.04), st(-0.1, 0.3, big) * l.wear);
        let tilt = (b.at - 0.5).dot(Vec2::new(b.rnd(3) - 0.5, b.rnd(4) - 0.5));
        let h = 0.72 + 0.22 * tilt + 0.10 * (b.rnd(5) - 0.5) + 0.06 * fine + 0.05 * big;
        Texel::new(mix(soil, c, on), 0.22 + (h - 0.22) * on, 0.88)
    })
}
pub fn cobbles(l: &Look) -> Surface {
    let (t, tone) = (l.tile(44), l.tone(0.175, 0.168, 0.160));
    Surface::new(l.px, 1.8, 0.045, |p| {
        let b = bond(t.warp(p, 6, 0.018, 1), [15, 18], 0.5, 1.8);
        let q = (b.at - 0.5) * 2.0;
        let (fine, big) = (t.fbm(p, [60; 2], 4, 0.6, 2), t.fbm(p, [4; 2], 4, 0.6, 3));
        // Kissen mit runden Ecken
        let r = (q.x.abs().powf(3.4) + q.y.abs().powf(3.4)).powf(1.0 / 3.4) + 0.05 * fine + 0.10 * (b.rnd(1) - 0.5);
        let top = (1.0 - (r / 0.93).min(1.0).powi(4)).max(0.0).sqrt();
        let on = st(0.0, 0.30, top);
        let own = mix(V(0.95, 1.0, 1.08), V(1.14, 1.02, 0.88), b.rnd(2) * b.rnd(3) * 1.6);
        let c = tone * own * (0.65 + 0.7 * b.rnd(4) + 0.3 * fine);
        let sand = mix(V(0.12, 0.10, 0.075), V(0.24, 0.205, 0.155), 0.5 + 0.9 * fine);
        let h = 0.12 + 0.06 * fine + on * (0.45 * top + 0.22 * b.rnd(5) + 0.10 * big);
        Texel::new(mix(sand, c, on), h, 0.90 - on * (0.18 + 0.30 * l.wear * top))
    })
}
pub(super) fn glaze(t: Tile, p: Vec2, tone: Vec3, own: f32, on: f32, l: &Look) -> Texel {
    let fine = t.fbm(p, [120; 2], 3, 0.6, 61);
    let craze = st(0.02, 0.004, {
        let (a, b, _) = t.cells(t.warp(p, 20, 0.004, 62), 60, 63);
        b - a
    }) * l.wear;
    let grime = st(0.0, 0.6, t.fbm(p, [5; 2], 5, 0.6, 64)) * l.wear;
    let c = tone * (0.92 + 0.14 * own) * (1.0 - 0.30 * craze) * (1.0 - 0.15 * grime);
    let joint = V(0.38, 0.37, 0.35) * (1.0 - 0.6 * l.wear) * (1.0 + 0.2 * fine);
    let wave = 0.02 * t.fbm(p, [14; 2], 2, 0.5, 65);
    Texel::new(mix(joint, c, on), 0.3 + on * (0.5 + 0.05 * (own - 0.5) + wave), 0.85 - on * (0.77 - 0.22 * grime))
}
pub fn tiles(l: &Look) -> Surface {
    let (t, tone) = (l.tile(45), l.tone(0.62, 0.64, 0.62));
    Surface::new(l.px, 1.2, 0.005, |p| {
        let b = bond(p, [8, 8], 0.0, 1.2);
        glaze(t, p, tone, b.rnd(1), st(0.0012, 0.0035, b.edge), l)
    })
}
pub fn tiles_hex(l: &Look) -> Surface {
    let (t, tone) = (l.tile(46), l.tone(0.60, 0.58, 0.53));
    Surface::new(l.px, 0.72, 0.004, |p| {
        let b = hexagons(p, [12, 14], 0.72);
        let dark = (b.id.1 % 7 == 3 && b.id.0 % 6 == 1) as u32 as f32;
        glaze(t, p, mix(tone, V(0.02, 0.022, 0.028), dark), b.rnd(1), st(0.0010, 0.0028, b.edge), l)
    })
}
pub fn marble(l: &Look) -> Surface {
    let (t, tone) = (l.tile(47), l.tone(0.72, 0.71, 0.69));
    Surface::new(l.px, 2.0, 0.0012, |p| {
        let q = t.warp(t.warp(p, 2, 0.16, 1), 7, 0.035, 2);
        let vein = |f: i32, s: u32, w: f32| st(1.0 - w, 1.0, t.ridge(q, [f, f + 1], 4, 0.38, s));
        let (large, small) = (vein(2, 3, 0.42), vein(5, 4, 0.30));
        let cloud = t.fbm(q, [3; 2], 5, 0.55, 5);
        let k = (0.75 * large + 0.35 * small * st(-0.2, 0.3, cloud)).min(1.0);
        let c = tone * (0.94 + 0.16 * cloud);
        let c = mix(c, tone * V(0.30, 0.31, 0.34), k * 0.85);
        let dull = st(-0.1, 0.5, t.fbm(p, [6; 2], 5, 0.6, 6)) * l.wear;
        Texel::new(mix(c, V(0.52, 0.40, 0.24), 0.35 * small * large), 0.5 - 0.1 * k, 0.08 + 0.22 * dull)
    })
}
pub fn terrazzo(l: &Look) -> Surface {
    let (t, tone) = (l.tile(48), l.tone(0.58, 0.56, 0.52));
    Surface::new(l.px, 1.0, 0.0010, |p| {
        let q = t.warp(p, 22, 0.010, 1);
        let mut c = tone * (0.95 + 0.12 * t.fbm(p, [90; 2], 3, 0.6, 2));
        for (n, keep, s) in [(70, 0.45, 3), (34, 0.50, 4), (19, 0.62, 5)] {
            let (a, b, id) = t.cells(q, n, s);
            let on = st(0.10, 0.14, b - a) * st(keep, keep + 0.01, id);
            let k = id * 23.0 % 1.0;
            let chip = match (k * 5.0) as u32 {
                0 => V(0.62, 0.58, 0.50),
                1 => V(0.10, 0.10, 0.11),
                2 => V(0.36, 0.15, 0.10),
                3 => V(0.30, 0.31, 0.30),
                _ => V(0.52, 0.38, 0.24),
            };
            c = mix(c, chip * (0.85 + 0.3 * (id * 57.0 % 1.0)), on);
        }
        let dull = st(-0.1, 0.5, t.fbm(p, [5; 2], 5, 0.6, 6)) * l.wear;
        Texel::new(c, 0.5, 0.12 + 0.25 * dull)
    })
}

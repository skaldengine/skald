//! Wände und Dächer.
use crate::{Look, grid::bond};
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, st};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Ein Ziegel an der Stelle: Farbe, Höhe, Rauheit, und wie sehr er da ist statt der Fuge
fn bricks(t: Tile, p: Vec2, l: &Look, tone: Vec3) -> (Texel, f32) {
    let q = t.warp(p, 6, 0.0035, 1);
    let b = bond(q, [6, 20], 0.5, 1.5);
    let (big, fine) = (t.fbm(p, [5; 2], 4, 0.55, 2), t.fbm(p, [90; 2], 4, 0.6, 3));
    let chip = st(0.25, 0.55, t.fbm(p, [22; 2], 4, 0.6, 4)) * l.wear;
    let on = st(0.004, 0.011, b.edge + 0.0022 * fine - 0.007 * chip);
    // Brand: manche Steine dunkel, manche fast gelb
    let fire = b.rnd(1);
    let c = mix(tone * V(0.55, 0.45, 0.50), tone * V(1.30, 1.55, 1.60), 0.15 + 0.62 * fire + 0.35 * big + 0.3 * fine);
    let c = mix(c, V(0.045, 0.035, 0.035), 0.75 * st(0.86, 0.97, b.rnd(2)));
    let pit = st(0.30, 0.55, t.fbm(p, [70; 2], 3, 0.55, 5));
    let tilt = (b.at - 0.5).dot(Vec2::new(b.rnd(3) - 0.5, b.rnd(4) - 0.5));
    let h = 0.62 + 0.16 * b.rnd(5) + 0.10 * tilt + 0.10 * fine - 0.22 * pit - 0.25 * chip;
    (Texel::new(c * (1.0 - 0.45 * pit), h, 0.88), on)
}
pub fn brick(l: &Look) -> Surface {
    let t = l.tile(21);
    let tone = l.tone(0.30, 0.105, 0.062);
    Surface::new(l.px, 1.5, 0.018, |p| {
        let (b, on) = bricks(t, p, l, tone);
        let sand = t.fbm(p, [120; 2], 3, 0.65, 8);
        let lost = st(0.10, 0.42, t.fbm(p, [8; 2], 4, 0.6, 9)) * l.wear;
        let mortar = mix(V(0.20, 0.185, 0.165), V(0.40, 0.375, 0.335), 0.5 + 0.7 * sand);
        // Ausblühungen laufen über beides
        let salt = st(0.22, 0.60, t.fbm(p, [4, 3], 5, 0.62, 10)) * 0.35 * l.wear;
        let c = mix(mix(mortar, b.col, on), V(0.52, 0.50, 0.47), salt);
        let low = 0.30 + 0.10 * sand - 0.25 * lost;
        Texel::new(c, low + (b.h - low) * on, 0.93 - 0.06 * on)
    })
}
pub fn brick_painted(l: &Look) -> Surface {
    let t = l.tile(22);
    let tone = l.tone(0.66, 0.64, 0.59);
    Surface::new(l.px, 1.5, 0.016, |p| {
        let (b, on) = bricks(t, p, l, V(0.30, 0.105, 0.062));
        let bare = mix(V(0.33, 0.31, 0.28), b.col, on);
        let h = 0.32 + (b.h - 0.32) * on;
        let q = t.warp(p, 12, 0.02, 12);
        let gone = t.fbm(q, [6; 2], 6, 0.6, 13) + 0.35 * (b.h - 0.6) * on;
        let k = st(0.62 - 0.85 * l.wear, 0.60 - 0.85 * l.wear, gone);
        let dirt = 0.5 + 0.5 * t.fbm(p, [3, 7], 5, 0.6, 14);
        let coat = tone * (0.78 + 0.22 * dirt) * (0.90 + 0.10 * on);
        Texel::new(mix(bare, coat, k), h + 0.07 * k, 0.90 - 0.32 * k)
    })
}
pub fn ashlar(l: &Look) -> Surface {
    let t = l.tile(23);
    let tone = l.tone(0.40, 0.355, 0.285);
    Surface::new(l.px, 2.4, 0.03, |p| {
        let b = bond(t.warp(p, 5, 0.0015, 1), [3, 6], 0.5, 2.4);
        let (big, fine) = (t.fbm(p, [4; 2], 6, 0.58, 2), t.fbm(p, [70; 2], 5, 0.62, 3));
        let broken = st(0.25, 0.5, t.fbm(p, [15; 2], 5, 0.6, 4)) * l.wear;
        let on = st(0.002, 0.014, b.edge + 0.003 * fine - 0.022 * broken);
        let pit = st(0.30, 0.55, t.fbm(p, [34; 2], 4, 0.55, 5));
        let c = tone * (0.80 + 0.36 * b.rnd(1) + 0.30 * big + 0.22 * fine) * (1.0 - 0.35 * pit);
        let c = mix(c, c * V(1.12, 0.96, 0.76), b.rnd(2));
        let run = st(0.05, 0.5, t.fbm(p, [22, 2], 4, 0.55, 6)) * l.wear;
        let h = 0.6 + 0.12 * b.rnd(3) + 0.16 * big + 0.10 * fine - 0.14 * pit;
        Texel::new(c * (0.40 + 0.60 * on) * (1.0 - 0.35 * run), 0.18 + (h - 0.18) * on, 0.86)
    })
}
pub fn rubble(l: &Look) -> Surface {
    let t = l.tile(24);
    let tone = l.tone(0.27, 0.25, 0.22);
    Surface::new(l.px, 2.0, 0.07, |p| {
        let q = t.warp(p, 7, 0.022, 1);
        let (a, b, id) = t.cells(q, 8, 2);
        let (big, fine) = (t.ridge(p, [9; 2], 5, 0.55, 3), t.fbm(p, [80; 2], 4, 0.6, 4));
        let on = st(0.03, 0.20, b - a + 0.05 * fine);
        // Warm bis kühl, nie grün oder rosa
        let warm = (id * 7.3).fract();
        let own = mix(V(0.98, 1.02, 1.10), V(1.24, 1.08, 0.88), warm);
        let stone = tone * own * (0.72 + 0.5 * id + 0.35 * big + 0.3 * fine);
        let sand = t.fbm(p, [130; 2], 3, 0.6, 6);
        let mortar = mix(V(0.19, 0.17, 0.145), V(0.36, 0.33, 0.28), 0.5 + 0.8 * sand);
        let low = 0.26 + 0.08 * sand - 0.22 * l.wear * st(0.0, 0.4, t.fbm(p, [6; 2], 4, 0.5, 7));
        let h = 0.55 + 0.25 * id + 0.30 * (1.0 - (a * 1.25).min(1.0).powi(2)) + 0.18 * big + 0.06 * fine;
        Texel::new(mix(mortar, stone, on), low + (h - low) * on, 0.92 - 0.08 * on)
    })
}
pub fn cinder_block(l: &Look) -> Surface {
    let t = l.tile(25);
    let tone = l.tone(0.34, 0.335, 0.32);
    Surface::new(l.px, 1.6, 0.014, |p| {
        let b = bond(p, [4, 8], 0.5, 1.6);
        let (a, _, id) = t.cells(p, 150, 1);
        let hole = st(0.30, 0.12, a) * st(0.45, 0.6, id);
        let (big, fine) = (t.fbm(p, [4; 2], 5, 0.55, 2), t.fbm(p, [110; 2], 3, 0.6, 3));
        let on = st(0.003, 0.009, b.edge + 0.002 * fine);
        let c = tone * (0.85 + 0.25 * b.rnd(1) + 0.18 * big + 0.25 * fine) * (1.0 - 0.6 * hole);
        let stain = st(0.1, 0.55, t.fbm(p, [9, 2], 5, 0.6, 4)) * l.wear;
        let h = 0.75 + 0.12 * fine - 0.35 * hole;
        Texel::new(c * (0.72 + 0.28 * on) * (1.0 - 0.4 * stain), 0.35 + (h - 0.35) * on, 0.93)
    })
}
/// Beton ohne Form: Farbe, Höhe, Rauheit. `size`: Kante der Kachel in Metern, Lunker haben überall ihre wahre Größe
pub(super) fn cast(t: Tile, p: Vec2, l: &Look, tone: Vec3, size: f32) -> Texel {
    let (big, mid, fine) =
        (t.fbm(p, [3; 2], 6, 0.6, 31), t.fbm(p, [17; 2], 5, 0.6, 32), t.fbm(p, [150; 2], 3, 0.6, 33));
    // Lunker: wenige große, dazu feine Poren in Nestern. Jeder hat seine eigene Größe, keiner ist kreisrund
    let q = t.warp(p, 90, 0.0022, 38);
    let (many, few) = ((size / 0.035).round(), (size / 0.11).round());
    let (a, _, id) = t.cells(q, few as i32, 34);
    let (b, _, id2) = t.cells(q, many as i32, 39);
    // Loch mit dem Halbmesser r in Metern, d von der Mitte. Ist es kleiner als ein Bildpunkt, bleibt ein blasser Fleck
    let dot = size / l.px as f32;
    let pore = |d: f32, r: f32| {
        let soft = (0.5 * r).max(dot);
        st(r + 0.5 * soft, r - 0.5 * soft, d) * (2.0 * r / dot).min(1.0).powi(2)
    };
    let nest = st(-0.05, 0.30, big + 0.6 * mid);
    let wide = 0.0015 + 0.0045 * ((id - 0.86).max(0.0) / 0.14).powi(3);
    let large = pore(a * size / few, wide) * st(0.86, 0.87, id);
    let small = pore(b * size / many, 0.0024 * id2) * st(0.76, 0.80, id2) * nest;
    let hole = large.max(0.7 * small);
    let run = st(0.12, 0.60, t.fbm(p, [18, 2], 5, 0.6, 35)) * l.wear;
    let hair = st(0.985, 0.998, t.ridge(t.warp(p, 6, 0.05, 36), [2; 2], 3, 0.4, 37)) * st(0.35, 0.7, l.wear);
    let c = tone * (0.98 + 0.24 * big + 0.16 * mid + 0.10 * fine) * (1.0 - 0.5 * hole) * (1.0 - 0.38 * run);
    let h = 0.6 + 0.12 * big + 0.08 * mid + 0.05 * fine - 0.4 * hole - 0.5 * hair;
    Texel::new(c * (1.0 - 0.6 * hair), h, 0.80 + 0.08 * mid + 0.08 * run)
}
pub fn concrete(l: &Look) -> Surface {
    let (t, tone) = (l.tile(26), l.tone(0.36, 0.35, 0.33));
    Surface::new(l.px, 2.5, 0.010, |p| cast(t, p, l, tone, 2.5))
}
pub fn concrete_boards(l: &Look) -> Surface {
    let (t, tone) = (l.tile(27), l.tone(0.36, 0.35, 0.335));
    Surface::new(l.px, 2.0, 0.012, |p| {
        let c = cast(t, p, l, tone, 2.0);
        let b = bond(p, [1, 14], 0.0, 2.0);
        let grain = t.fbm(p + Vec2::new(b.rnd(1), 0.0), [5, 150], 3, 0.55, 2);
        let ring = t.ridge(p + Vec2::new(b.rnd(2), 0.0), [3, 60], 2, 0.5, 3);
        let gap = st(0.006, 0.001, b.edge + 0.001 * grain);
        let step = 0.20 * (b.rnd(3) - 0.5);
        Texel {
            col: c.col * (0.93 + 0.16 * b.rnd(4) + 0.10 * grain),
            h: c.h * 0.6 + step + 0.12 * grain + 0.10 * ring + 0.35 * gap,
            ..c
        }
    })
}
pub fn concrete_panels(l: &Look) -> Surface {
    let (t, tone) = (l.tile(28), l.tone(0.42, 0.415, 0.40));
    Surface::new(l.px, 3.0, 0.014, |p| {
        let c = cast(t, p, l, tone, 3.0);
        let b = bond(p, [2, 3], 0.0, 3.0);
        let seam = st(0.010, 0.006, b.edge);
        // Vier Ankerlöcher je Platte, gut zwei Zentimeter weit
        let d = (b.at - 0.5).abs() - Vec2::new(0.30, 0.26);
        let r = (d * Vec2::new(1.5, 1.0)).length();
        let hole = st(0.0135, 0.0100, r);
        let rim = st(0.024, 0.018, r) - hole;
        Texel {
            col: c.col * (0.92 + 0.14 * b.rnd(1)) * (1.0 - 0.75 * seam.max(hole)),
            h: 0.8 + 0.12 * (c.h - 0.6) - 0.7 * seam - 0.6 * hole - 0.06 * rim,
            rough: c.rough - 0.18,
            ..c
        }
    })
}
pub(super) fn render(t: Tile, p: Vec2, l: &Look, tone: Vec3) -> Texel {
    let (big, lump, fine) =
        (t.fbm(p, [3; 2], 5, 0.55, 41), t.billow(p, [26; 2], 4, 0.6, 42), t.fbm(p, [130; 2], 3, 0.6, 43));
    let sweep = t.fbm(t.warp(p, 4, 0.08, 44), [7, 30], 3, 0.5, 45);
    let run = st(0.15, 0.6, t.fbm(p, [16, 2], 5, 0.6, 46)) * l.wear;
    let c = tone * (0.95 + 0.16 * big + 0.07 * fine + 0.05 * sweep) * (1.0 - 0.32 * run);
    Texel::new(c, 0.6 + 0.12 * big + 0.12 * lump + 0.10 * sweep + 0.10 * fine, 0.92)
}
pub fn plaster(l: &Look) -> Surface {
    let (t, tone) = (l.tile(29), l.tone(0.62, 0.56, 0.46));
    Surface::new(l.px, 2.0, 0.009, |p| render(t, p, l, tone))
}
pub fn plaster_old(l: &Look) -> Surface {
    let (t, tone) = (l.tile(30), l.tone(0.60, 0.51, 0.38));
    let cut = 0.42 - 0.65 * l.wear;
    Surface::new(l.px, 3.0, 0.030, |p| {
        // Drei Meter Kachel: darunter liegen zwei Ziegelbilder nebeneinander
        let (b, on) = bricks(t, p * 2.0, l, V(0.30, 0.115, 0.070));
        let sand = t.fbm(p, [240; 2], 3, 0.6, 8);
        let wall = mix(V(0.30, 0.28, 0.25) * (1.0 + 0.4 * sand), b.col, on);
        let h = 0.18 + 0.28 * b.h * on;
        let q = t.warp(p, 14, 0.015, 9);
        let gone = t.fbm(q, [4; 2], 7, 0.56, 10);
        let k = st(cut + 0.015, cut, gone);
        // Am Rand liegt der graue Unterputz frei
        let under = st(cut - 0.05, cut, gone) * k;
        let c = render(t, p, l, tone);
        let near = st(cut - 0.22, cut, gone) * k;
        let coat = mix(c.col * (1.0 - 0.22 * near), V(0.33, 0.31, 0.28), under);
        Texel::new(mix(wall, coat, k), h + (0.78 + 0.16 * (c.h - 0.6) - 0.18 * under - h) * k, 0.93)
    })
}
pub fn roof_tiles(l: &Look) -> Surface {
    let (t, tone) = (l.tile(31), l.tone(0.33, 0.115, 0.060));
    Surface::new(l.px, 2.0, 0.055, |p| {
        let b = bond(p, [10, 7], 0.0, 2.0);
        // Hohlpfanne: rund in x, zur Unterkante hin höher
        let x = (b.at.x - 0.5) * 2.0;
        let arch = (1.0 - x * x * 0.94).max(0.0).sqrt();
        let (big, fine) = (t.fbm(p, [6; 2], 5, 0.6, 1), t.fbm(p, [90; 2], 4, 0.6, 2));
        let lip = st(1.0, 0.985, b.at.y);
        let h = 0.50 * arch + 0.42 * b.at.y * lip + 0.03 * fine + 0.05 * b.rnd(1);
        let c = tone * (0.70 + 0.60 * b.rnd(2) + 0.35 * big + 0.25 * fine) * (0.45 + 0.55 * st(0.0, 0.35, arch));
        let moss = st(0.10, 0.45, t.fbm(p, [12; 2], 5, 0.62, 3) + 0.35 * (0.6 - arch)) * l.wear;
        Texel::new(mix(c, V(0.10, 0.115, 0.045), moss * 0.8), h + 0.04 * moss, 0.84 + 0.10 * moss)
    })
}
pub fn slate(l: &Look) -> Surface {
    let (t, tone) = (l.tile(32), l.tone(0.075, 0.082, 0.098));
    Surface::new(l.px, 2.0, 0.026, |p| {
        let b = bond(t.warp(p, 9, 0.003, 1), [9, 10], 0.5, 2.0);
        let (big, fine) = (t.fbm(p, [7; 2], 5, 0.6, 2), t.fbm(p, [30, 90], 4, 0.6, 3));
        let split = st(0.012, 0.004, (b.at.x.min(1.0 - b.at.x)) * 0.222);
        let rag = 0.03 * t.fbm(p, [40; 2], 3, 0.6, 5);
        let y = b.at.y + rag;
        let h =
            0.55 * y + 0.20 * (b.rnd(1) - 0.5) + 0.05 * fine + 0.08 * (b.rnd(2) - 0.5) * (b.at.x - 0.5) - 0.4 * split;
        let c = tone * (0.7 + 0.8 * b.rnd(3) + 0.35 * big + 0.3 * fine) * (0.5 + 0.5 * st(0.0, 0.14, y));
        let lichen = st(0.30, 0.42, t.fbm(p, [22; 2], 5, 0.62, 4)) * l.wear;
        Texel::new(mix(c, V(0.33, 0.34, 0.25), lichen * 0.7), h, 0.62 + 0.25 * lichen + 0.08 * fine)
    })
}

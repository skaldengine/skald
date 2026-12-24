//! Gelegtes aus Keramik, Zement und Glas.
use crate::{Look, floor::glaze, grid::bond};
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, st};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Fuge aus Zement: Farbe und Höhe, `dirty` = Alter
fn joint(t: Tile, p: Vec2, dirty: f32) -> (Vec3, f32) {
    let (sand, big) = (t.fbm(p, [180; 2], 3, 0.6, 401), t.fbm(p, [6; 2], 5, 0.6, 402));
    let dark = (dirty * (0.75 + 0.9 * big)).clamp(0.0, 1.0);
    (mix(V(0.40, 0.385, 0.36), V(0.085, 0.075, 0.062), 0.85 * dark) * (1.0 + 0.3 * sand), 0.08 * sand)
}
/// Wandfliesen im Verband wie in der U-Bahn, geschliffene Kante
pub fn tiles_metro(l: &Look) -> Surface {
    let (t, tone) = (l.tile(141), l.tone(0.66, 0.67, 0.63));
    Surface::new(l.px, 1.2, 0.0060, |p| {
        let b = bond(p, [6, 16], 0.5, 1.2);
        let chip = st(0.44, 0.52, t.fbm(p, [30; 2], 4, 0.6, 1)) * l.wear;
        let on = st(0.0010, 0.0026, b.edge - 0.003 * chip);
        let bevel = st(0.0020, 0.0130, b.edge);
        let g = glaze(t, p, tone, b.rnd(1), on, l);
        let (grout, sand) = joint(t, p, l.wear);
        // Keine sitzt ganz gerade, das sieht man im Glanz
        let tilt = (b.at - 0.5).dot(Vec2::new(b.rnd(2) - 0.5, b.rnd(3) - 0.5));
        let bare = V(0.52, 0.44, 0.35);
        let c = mix(grout, mix(g.col, bare, chip * st(0.012, 0.002, b.edge)), on);
        Texel::new(c, 0.12 + sand + on * (0.40 + 0.36 * bevel + 0.14 * tilt), g.rough)
    })
}
/// Schachbrett aus zwei Marmorsorten, jede Platte anders geschnitten
pub fn tiles_checker(l: &Look) -> Surface {
    let (t, tone) = (l.tile(142), l.tone(0.68, 0.655, 0.61));
    Surface::new(l.px, 1.6, 0.0022, |p| {
        let b = bond(p, [4, 4], 0.0, 1.6);
        let dark = (b.id.0 + b.id.1) & 1 == 1;
        let q = p + Vec2::new(b.rnd(1), b.rnd(2));
        let q = t.warp(t.warp(q, 3, 0.10, 1), 11, 0.022, 2);
        let vein = |f: i32, s: u32, w: f32| st(1.0 - w, 1.0, t.ridge(q, [f, f + 2], 4, 0.40, s));
        let (large, small, cloud) = (vein(3, 3, 0.26), vein(9, 4, 0.20), t.fbm(q, [6; 2], 5, 0.55, 5));
        let c = if dark {
            let c = V(0.022, 0.022, 0.024) * (1.0 + 0.6 * cloud);
            mix(c, V(0.42, 0.40, 0.37), 0.55 * large + 0.25 * small * st(-0.1, 0.3, cloud))
        } else {
            let c = mix(tone * (0.96 + 0.18 * cloud), tone * V(0.36, 0.37, 0.40), 0.65 * large);
            mix(c, tone * V(0.78, 0.62, 0.42), 0.45 * small)
        };
        let c = c * (0.90 + 0.20 * b.rnd(3));
        // Laufspuren: matt in der Mitte der Wege, an den Rändern noch blank
        let dull = st(-0.25, 0.40, t.fbm(p, [5; 2], 6, 0.6, 6)) * l.wear;
        let nick = st(0.38, 0.46, t.fbm(p, [36; 2], 4, 0.6, 7)) * l.wear * st(0.010, 0.002, b.edge);
        let gap = st(0.0016, 0.0007, b.edge - 0.003 * nick);
        let (grout, sand) = joint(t, p, 0.4 + 0.6 * l.wear);
        let h = 0.75 + 0.14 * (b.rnd(4) - 0.5) - 0.25 * nick - (0.45 - sand) * gap;
        let rough = 0.09 + 0.28 * dull + 0.30 * nick;
        Texel::new(mix(mix(c, c * 1.3 + 0.03, nick), grout, gap), h, rough + (0.9 - rough) * gap)
    })
}
/// Handgemachte Bodenplatten aus Ton: fleckig gebrannt, krumm, von Schritten poliert
pub fn terracotta(l: &Look) -> Surface {
    let (t, tone) = (l.tile(143), l.tone(0.38, 0.155, 0.075));
    Surface::new(l.px, 1.8, 0.0085, |p| {
        let b = bond(t.warp(p, 8, 0.0040, 1), [6, 6], 0.0, 1.8);
        let (big, mid) = (t.fbm(p + b.rnd(1), [7; 2], 5, 0.6, 2), t.fbm(p, [30; 2], 4, 0.6, 3));
        let fine = t.fbm(p, [150; 2], 3, 0.6, 4);
        // Ecken sind rund und oft bestoßen
        let c = (b.at - 0.5).abs() * 2.0;
        let corner = (c.x.powi(10) + c.y.powi(10)).powf(0.1);
        let chip = st(0.30, 0.45, t.fbm(p, [22; 2], 4, 0.6, 5)) * l.wear;
        let on = st(0.985, 0.955, corner + 0.012 * mid + 0.045 * chip);
        let fire = b.rnd(2) + 0.7 * big;
        let clay = mix(tone * V(0.66, 0.58, 0.60), tone * V(1.22, 1.42, 1.50), fire);
        // Kalkeinschlüsse und Löcher
        let (a, _, id) = t.cells(p, 90, 6);
        let lime = st(0.22, 0.14, a) * st(0.93, 0.94, id);
        let pit = st(0.24, 0.12, a) * st(0.88, 0.90, id) * (1.0 - st(0.93, 0.94, id));
        let clay = mix(clay * (1.0 + 0.22 * mid + 0.16 * fine), V(0.60, 0.50, 0.38), 0.7 * lime) * (1.0 - 0.4 * pit);
        let pol = st(-0.2, 0.35, t.fbm(p, [4; 2], 5, 0.6, 7)) * l.wear * st(1.0, 0.7, corner);
        let (grout, sand) = joint(t, p, l.wear);
        let dome = 1.0 - 0.5 * (c.x * c.x + c.y * c.y);
        let h = 0.55 + 0.16 * dome + 0.20 * (b.rnd(3) - 0.5) + 0.08 * big + 0.04 * fine - 0.14 * pit;
        let low = 0.22 + sand;
        Texel::new(mix(grout, clay, on), low + (h - low) * on, 0.92 - on * (0.18 + 0.28 * pol))
    })
}
/// Mosaik aus Glas- und Steinwürfeln, keine zwei gleich: Wellenbänder auf hellem Grund
pub fn mosaic(l: &Look) -> Surface {
    let (t, tone) = (l.tile(144), l.tone(0.030, 0.145, 0.235));
    let n = 36;
    Surface::new(l.px, 0.72, 0.0040, |p| {
        let b = bond(t.warp(p, 10, 0.0055, 1), [n; 2], 0.0, 0.72);
        // Der ganze Würfel hat eine Farbe, also zählt seine Mitte
        let mid = Vec2::new(b.id.0 as f32 + 0.5, b.id.1 as f32 + 0.5) / n as f32;
        let wave = 3.0 * mid.y + 0.16 * (mid.x * 2.0 * std::f32::consts::TAU).sin();
        let f = wave - wave.floor();
        let (r, k) = (b.rnd(1), b.rnd(2));
        let (glass, body) = if f < 0.36 {
            (1.0, tone * mix(V(0.55, 0.60, 0.70), V(1.6, 1.9, 1.7), r))
        } else if f < 0.44 {
            (1.0, mix(V(0.46, 0.30, 0.075), V(0.62, 0.45, 0.16), r))
        } else {
            (0.0, mix(V(0.44, 0.40, 0.33), V(0.66, 0.63, 0.56), r))
        };
        // Einzelne sind einmal ersetzt worden
        let body = if k > 0.965 { body * V(0.62, 0.58, 0.55) } else { body };
        let lost = k < 0.055 * l.wear;
        let fine = t.fbm(p, [150; 2], 3, 0.6, 3);
        let chip = 0.0016 * st(0.1, 0.5, t.fbm(p, [70; 2], 3, 0.6, 4));
        let on = if lost { 0.0 } else { st(0.0008, 0.0020, b.edge - chip) };
        let (grout, sand) = joint(t, p, l.wear);
        // Jeder sitzt ein wenig schief, daher das Funkeln
        let tilt = (b.at - 0.5).dot(Vec2::new(b.rnd(3) - 0.5, b.rnd(4) - 0.5));
        let h = 0.62 + 0.40 * tilt + 0.14 * (b.rnd(5) - 0.5) + 0.02 * fine;
        let low = 0.22 + sand - if lost { 0.08 } else { 0.0 };
        let c = body * (1.0 + 0.10 * fine + 0.10 * (b.at.y - 0.5));
        Texel::new(mix(grout, c, on), low + (h - low) * on, 0.90 - on * (0.42 + 0.34 * glass) * (1.0 - 0.35 * l.wear))
    })
}
/// Zementfliesen mit Ornament: Stern, Blätter und Ecken in drei Farben, abgelaufen
pub fn tiles_pattern(l: &Look) -> Surface {
    let (t, tone) = (l.tile(145), l.tone(0.070, 0.135, 0.165));
    let (light, warm) = (V(0.56, 0.53, 0.46), V(0.36, 0.125, 0.070));
    Surface::new(l.px, 1.2, 0.0024, |p| {
        let b = bond(p, [6, 6], 0.0, 1.2);
        // Die Farbe wurde in die Form gegossen, ihre Ränder sind nicht ganz scharf
        let blot = 0.012 * t.fbm(p + b.rnd(1), [60; 2], 3, 0.6, 1);
        let d = b.at - 0.5;
        let (r, w) = (d.length(), d.y.atan2(d.x));
        let soft = |e: f32, x: f32| st(e + 0.006, e - 0.006, x + blot);
        // Acht Blätter um die Mitte, ein Ring, in jeder Ecke ein Viertelkreis
        let petal = soft(0.30, r / (0.55 + 0.45 * (w * 4.0).cos().abs().powf(0.7)));
        let core = soft(0.085, r);
        let ring = soft(0.405, r) * (1.0 - soft(0.375, r));
        let corner = Vec2::new(0.5 - d.x.abs(), 0.5 - d.y.abs()).length();
        let (fan, eye) = (soft(0.26, corner) * (1.0 - soft(0.215, corner)), soft(0.12, corner));
        let mut c = mix(light, tone, petal);
        c = mix(c, warm, core.max(eye));
        c = mix(c, tone * 0.8, ring.max(fan));
        let (big, fine) = (t.fbm(p, [5; 2], 6, 0.6, 2), t.fbm(p, [130; 2], 3, 0.6, 3));
        // Abgelaufen wird das Muster blass, dort liegt der graue Kern
        let pale = st(-0.05, 0.60, big + 0.25 * t.fbm(p, [40; 2], 4, 0.6, 4)) * l.wear;
        let c = mix(c * (0.90 + 0.18 * b.rnd(2) + 0.14 * fine), V(0.40, 0.375, 0.335), 0.55 * pale);
        let crack = b.rnd(3) < 0.14 * l.wear;
        let line =
            (d.x * (b.rnd(4) - 0.5) + d.y * 0.6 + 0.05 * t.fbm(p, [18; 2], 4, 0.6, 5) + 0.1 * (b.rnd(5) - 0.5)).abs();
        let split = if crack { st(0.0050, 0.0015, line) } else { 0.0 };
        let gap = st(0.0013, 0.0006, b.edge);
        let (grout, sand) = joint(t, p, 0.3 + 0.7 * l.wear);
        let h = 0.72 + 0.16 * (b.rnd(6) - 0.5) + 0.03 * fine - 0.05 * pale - 0.30 * split - (0.40 - sand) * gap;
        let shine = st(0.45, -0.20, big) * l.wear;
        Texel::new(mix(c * (1.0 - 0.6 * split), grout, gap), h, 0.70 + 0.14 * pale - 0.26 * shine + 0.15 * gap)
    })
}

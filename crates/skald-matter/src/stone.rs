//! Naturstein: gewachsen, gebrochen, geschliffen.
use crate::Look;
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, mix, rnd, st};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Sandstein im Bruch: Schichten verschieden hart und verschieden gefärbt, weiche sind ausgewaschen
pub fn sandstone(l: &Look) -> Surface {
    let (t, tone) = (l.tile(121), l.tone(0.44, 0.300, 0.175));
    let n = 17;
    Surface::new(l.px, 3.0, 0.070, |p| {
        let q = t.warp(p, 13, 0.006, 1);
        let y = q.y * n as f32 + 1.1 * t.fbm(q, [2, 1], 4, 0.5, 2);
        let (i, f) = (y.floor() as i32, y - y.floor());
        let r = |k: i32, s: u32| rnd(k.rem_euclid(n), 3, l.seed.wrapping_mul(7).wrapping_add(200 + s));
        // Zum Nachbarn hin geht eine Schicht in die nächste über, mal scharf, mal weich
        let soft = 0.10 + 0.30 * r(i, 1);
        let to = st(1.0 - soft, 1.0, f);
        let own = |s: u32| r(i, s) + (r(i + 1, s) - r(i, s)) * to;
        let (hard, red, pale) = (own(2), own(3), own(4));
        let (mid, fine) = (t.fbm(q, [11, 40], 5, 0.6, 3), t.fbm(p, [170; 2], 3, 0.62, 4));
        let lines = t.fbm(q, [4, 150], 2, 0.5, 5);
        // Weiche Schichten bekommen Waben
        let (a, _, id) = t.cells(t.warp(p, 20, 0.010, 6), 26, 7);
        let comb = st(0.42, 0.18, a) * st(0.35, 0.5, id) * st(0.50, 0.25, hard) * (0.4 + 0.6 * l.wear);
        let split = st(0.90, 0.985, t.ridge(q, [4, 2], 3, 0.45, 8)) * st(0.0, 0.3, t.fbm(p, [5; 2], 3, 0.5, 9) + 0.15);
        let c = mix(tone * V(0.92, 1.02, 1.10), tone * V(1.02, 0.66, 0.50), red * 0.8);
        let c = mix(c, tone * V(1.35, 1.45, 1.62), 0.6 * pale * pale);
        let c = c * (1.0 + 0.22 * mid + 0.16 * lines + 0.16 * fine) * (1.0 - 0.40 * comb) * (1.0 - 0.60 * split);
        let belly = 1.0 - (2.0 * f - 1.0).powi(2);
        let h = 0.20 + 0.50 * hard + 0.10 * belly * hard + 0.16 * mid + 0.04 * lines + 0.03 * fine;
        Texel::new(c, h - 0.22 * comb - 0.30 * split, 0.92)
    })
}
/// Granit, poliert: Feldspat, Quarz und Glimmer greifen ineinander
pub fn granite(l: &Look) -> Surface {
    let (t, tone) = (l.tile(122), l.tone(0.43, 0.36, 0.33));
    Surface::new(l.px, 1.2, 0.0006, |p| {
        let q = t.warp(p, 40, 0.005, 1);
        let ((a, b, id), (_, _, id2)) = (t.cells(q, 95, 2), t.cells(q + 0.031, 210, 3));
        let (cloud, fine) = (t.fbm(p, [4; 2], 5, 0.55, 4), t.fbm(p, [240; 2], 2, 0.6, 5));
        // Glimmer liegt in Schwärmen
        let mica = st(0.80, 0.84, id2 + 0.22 * t.fbm(p, [15; 2], 4, 0.6, 6));
        let quartz = st(0.52, 0.56, id) * st(0.86, 0.82, id);
        let white = st(0.84, 0.88, id);
        let c = tone * (0.86 + 0.34 * (id * 19.0 % 1.0));
        let c = mix(c, V(0.21, 0.205, 0.205), quartz);
        let c = mix(c, V(0.60, 0.585, 0.56), white);
        let c = mix(c, V(0.018, 0.018, 0.020), mica) * (1.0 + 0.16 * cloud + 0.10 * fine);
        let dull = st(-0.1, 0.5, t.fbm(p, [6; 2], 5, 0.6, 7)) * l.wear;
        let seam = st(0.05, 0.0, b - a);
        let h = 0.6 - 0.25 * mica - 0.15 * seam + 0.05 * fine;
        Texel::new(c, h, 0.10 + 0.10 * mica + 0.05 * seam + 0.30 * dull)
    })
}
/// Travertin: waagerecht gebändert, voll länglicher Löcher
pub fn travertine(l: &Look) -> Surface {
    let (t, tone) = (l.tile(123), l.tone(0.56, 0.475, 0.365));
    Surface::new(l.px, 2.4, 0.007, |p| {
        let q = t.warp(p, 4, 0.030, 1);
        let bands = t.fbm(q, [2, 17], 5, 0.62, 2);
        let thin = t.fbm(q, [6, 120], 3, 0.6, 3);
        let nest = st(-0.10, 0.30, t.fbm(q, [4, 22], 4, 0.6, 4));
        let deep = t.fbm(t.warp(q, 40, 0.004, 5), [34, 110], 4, 0.6, 6);
        let cut = 0.40 - 0.14 * l.wear;
        let hole = st(cut, cut + 0.07, deep) * nest;
        let rim = st(cut - 0.10, cut, deep) * nest * (1.0 - hole);
        let fine = t.fbm(p, [190; 2], 2, 0.6, 7);
        let c = mix(tone * V(1.18, 1.20, 1.24), tone * V(0.72, 0.60, 0.48), 0.5 + 0.75 * bands);
        let c = c * (1.0 + 0.16 * thin + 0.06 * fine) * (1.0 - 0.10 * rim) * (1.0 - 0.62 * hole);
        let dull = st(-0.2, 0.5, t.fbm(p, [5; 2], 5, 0.6, 8)) * l.wear;
        let rough = 0.30 + 0.06 * bands + 0.24 * dull + 0.12 * rim;
        Texel::new(c, 0.85 + 0.03 * thin - 0.70 * hole - 0.06 * rim, rough + (0.92 - rough) * hole)
    })
}
/// Basalt: erkaltet, in Blöcke gesprungen, voller Blasen
pub fn basalt(l: &Look) -> Surface {
    let (t, tone) = (l.tile(124), l.tone(0.082, 0.080, 0.082));
    Surface::new(l.px, 2.6, 0.090, |p| {
        let q = t.warp(t.warp(p, 4, 0.05, 1), 17, 0.010, 2);
        let ((a, b, id), (c, d, id2)) = (t.cells(q, 6, 3), t.cells(q, 15, 4));
        let (big, small) = (st(0.015, 0.11, b - a), st(0.01, 0.10, d - c));
        let (mid, fine) = (t.billow(p, [26; 2], 5, 0.6, 5), t.fbm(p, [130; 2], 3, 0.62, 6));
        // Blasen in Schwärmen, kleine und große
        let foam = st(-0.05, 0.35, t.fbm(p, [5; 2], 4, 0.6, 7));
        let ((e, _, r), (g, _, r2)) = (t.cells(p, 88, 8), t.cells(p, 190, 9));
        let bubble = (st(0.10 + 0.25 * r, 0.05, e) * st(0.45, 0.55, r)).max(0.6 * st(0.30, 0.12, g) * st(0.4, 0.5, r2));
        let bubble = bubble * foam;
        let rust = st(0.15, 0.55, t.fbm(p, [9; 2], 6, 0.62, 10)) * l.wear;
        let col = tone * (0.80 + 0.35 * id + 0.22 * id2) * (1.0 + 0.40 * mid + 0.30 * fine);
        let col = mix(col, V(0.135, 0.085, 0.052) * (1.0 + 0.4 * fine), 0.55 * rust);
        let h = 0.18 + big * (0.36 + 0.26 * id) + 0.12 * small * (0.4 + id2) + 0.12 * mid + 0.05 * fine;
        Texel::new(col * (0.45 + 0.55 * big) * (1.0 - 0.45 * bubble), h - 0.09 * bubble, 0.86 + 0.08 * rust)
    })
}
/// Unregelmäßige Platten aus Naturstein, gespalten, Erde und Moos in den Fugen
pub fn flagstones(l: &Look) -> Surface {
    let (t, tone) = (l.tile(125), l.tone(0.245, 0.235, 0.215));
    Surface::new(l.px, 2.8, 0.038, |p| {
        let q = t.warp(t.warp(p, 5, 0.022, 1), 30, 0.0030, 2);
        let (a, b, id) = t.cells(q, 6, 3);
        let r = |k: f32| (id * (17.3 + 11.7 * k)).fract();
        let (mid, fine) = (t.fbm(p, [16; 2], 5, 0.6, 4), t.fbm(p, [150; 2], 3, 0.6, 5));
        let broken = st(0.35, 0.6, t.fbm(p, [14; 2], 4, 0.6, 6)) * l.wear;
        let on = st(0.030, 0.085, b - a + 0.018 * fine - 0.05 * broken);
        // Spaltflächen: flache Stufen, jede Platte bricht anders
        let away = Vec2::new(r(1.0), r(2.0));
        let steps = (t.fbm(p + away, [4, 6], 5, 0.55, 7) * 5.0 + 9.0 * r(3.0)).rem_euclid(1.0);
        let cleft = st(0.0, 0.10, steps) * (1.0 - 0.8 * steps);
        let own = mix(V(0.92, 0.98, 1.08), V(1.18, 1.03, 0.84), r(4.0));
        let c = tone * own * (0.72 + 0.55 * r(5.0)) * (1.0 + 0.24 * mid + 0.18 * fine - 0.10 * cleft);
        let green = st(-0.05, 0.35, t.fbm(p, [6; 2], 5, 0.62, 8) + 0.5 * l.wear - 0.25);
        let soil = mix(V(0.095, 0.072, 0.048), V(0.060, 0.088, 0.026), green) * (1.0 + 0.5 * fine);
        let h = 0.62 + 0.16 * r(6.0) + 0.14 * cleft + 0.08 * mid + 0.03 * fine;
        let low = 0.22 + 0.10 * fine + 0.14 * green;
        Texel::new(mix(soil, c, on), low + (h - low) * on, 0.95 - on * (0.12 + 0.10 * r(7.0)))
    })
}

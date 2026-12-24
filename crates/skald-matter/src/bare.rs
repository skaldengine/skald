//! Boden, auf dem nichts lebt: Gletscher, Schnee, Salz, fließende Glut.
use crate::Look;
use glam::Vec3;
use skald_asset::make::{Surface, Texel, mix, st};
use std::f32::consts::TAU;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Gletschereis: vom Schmelzwasser ausgewaschen, mit Staub in den Mulden und alten Spalten
pub fn glacier(l: &Look) -> Surface {
    let (t, tone) = (l.tile(191), l.tone(0.40, 0.58, 0.66));
    Surface::new(l.px, 4.0, 0.120, |p| {
        let q = t.warp(t.warp(p, 3, 0.07, 1), 16, 0.014, 2);
        let (a, b, id) = t.cells(q, 9, 3);
        // Mulden wie in getriebenem Metall, dazwischen scharfe Grate
        let (cup, crest) = ((a * a * 0.9).min(b * b), st(0.22, 0.0, b - a));
        let (big, mid, fine) =
            (t.fbm(p, [3; 2], 6, 0.58, 4), t.fbm(p, [24; 2], 5, 0.6, 5), t.fbm(p, [170; 2], 3, 0.6, 6));
        let layer = t.fbm(q, [2, 9], 4, 0.55, 7);
        let split = st(0.93, 0.995, t.ridge(q, [3; 2], 3, 0.36, 8)) * st(-0.25, 0.15, t.fbm(p, [3; 2], 3, 0.5, 9));
        let heal = st(0.60, 0.95, t.ridge(q, [3; 2], 3, 0.36, 8)) * 0.4;
        // Altes, dichtes Eis ist blau, luftiges weiß
        let airy = (0.42 + 1.1 * layer + 0.5 * mid + 0.35 * crest + heal).clamp(0.0, 1.0);
        let c = mix(tone * V(0.42, 0.66, 0.84), V(0.76, 0.83, 0.87), airy) * (0.88 + 0.12 * id + 0.10 * fine);
        let ((d, _, k), swarm) = (t.cells(p, 170, 10), t.fbm(p, [6; 2], 5, 0.6, 11));
        // Staubkörner schmelzen sich Löcher
        let hole = st(0.30, 0.15, d) * st(0.70, 0.75, k + 0.35 * swarm);
        let dust = st(0.0, 0.50, swarm + 0.55 * l.wear - 0.20 - 0.9 * crest + 0.4 * (0.3 - cup)) * l.wear;
        let c = mix(c, V(0.115, 0.105, 0.095) * (1.0 + 0.6 * fine), (0.62 * dust + 0.50 * hole).min(0.9));
        let c = mix(c, tone * V(0.10, 0.24, 0.36), 0.85 * split);
        let h = 0.42 + 0.36 * cup + 0.10 * crest + 0.20 * big + 0.09 * mid + 0.02 * fine - 0.10 * hole - 0.50 * split;
        Texel::new(c, h, 0.20 + 0.34 * airy + 0.05 * fine + 0.40 * dust)
    })
}
/// Schnee, vom Wind gepresst: flache Wehen mit scharfer Kante, Körner. Abgenutzt = verharscht und schmutzig
pub fn snow(l: &Look) -> Surface {
    let (t, tone) = (l.tile(192), l.tone(0.82, 0.86, 0.91));
    Surface::new(l.px, 3.0, 0.070, |p| {
        let q = t.warp(p, 3, 0.090, 1);
        // Wehen: flach im Wind, steil dahinter, keine läuft durch das ganze Bild
        let x = (q.y * 5.0 + 0.9 * t.fbm(p, [4, 2], 4, 0.52, 2)).rem_euclid(1.0);
        let drift = if x < 0.80 { x / 0.80 } else { (1.0 - x) / 0.20 };
        let drift = st(0.0, 1.0, drift) * st(-0.30, 0.25, t.fbm(p, [4; 2], 4, 0.55, 3));
        let ripple = (q.y * 34.0 + 1.6 * t.fbm(p, [9, 5], 3, 0.5, 4)) * TAU;
        let ripple = ripple.sin() * 0.5 * st(-0.1, 0.35, t.fbm(p, [5; 2], 4, 0.6, 5));
        let (big, mid) = (t.fbm(p, [3; 2], 5, 0.5, 6), t.fbm(p, [22; 2], 5, 0.62, 7));
        let ((_, _, id), fine) = (t.cells(p, 330, 8), t.fbm(p, [160; 2], 3, 0.62, 9));
        // Harsch: eine gefrorene Haut, die in Schollen bricht
        let (a, b, k) = t.cells(t.warp(q, 14, 0.016, 10), 13, 11);
        let hard = st(0.05, 0.40, t.fbm(p, [4; 2], 5, 0.6, 12) + 0.25 * drift) * l.wear;
        let broken = st(0.60, 0.50, k) * hard;
        let edge = st(0.10, 0.02, b - a) * hard;
        let c = tone * (0.93 + 0.05 * drift + 0.05 * mid + 0.04 * fine + 0.06 * (id - 0.5));
        let c = mix(c, tone * V(0.72, 0.82, 0.95), 0.45 * hard * (1.0 - broken));
        let dirt = st(0.15, 0.60, t.fbm(p, [6; 2], 6, 0.62, 13)) * l.wear * l.wear;
        let c = mix(c, V(0.34, 0.31, 0.27), 0.40 * dirt) * (1.0 - 0.16 * edge);
        let h = 0.30 + 0.42 * drift + 0.05 * ripple + 0.24 * big + 0.08 * mid + 0.03 * fine;
        Texel::new(c, h - 0.13 * broken - 0.05 * edge - 0.02 * a, 0.86 - 0.42 * hard * (1.0 - broken))
    })
}
/// Salzpfanne: Platten, an deren Rändern das Salz emporwächst
pub fn salt(l: &Look) -> Surface {
    let (t, tone) = (l.tile(193), l.tone(0.70, 0.675, 0.63));
    Surface::new(l.px, 4.0, 0.075, |p| {
        let q = t.warp(t.warp(p, 5, 0.030, 1), 28, 0.0060, 2);
        let ((a, b, id), (c, d, _)) = (t.cells(q, 6, 3), t.cells(q, 21, 4));
        let (big, mid, fine) =
            (t.fbm(p, [3; 2], 5, 0.58, 5), t.billow(p, [26; 2], 5, 0.62, 6), t.fbm(p, [190; 2], 2, 0.6, 7));
        // Der Wulst ist nicht überall gleich hoch und oft in der Mitte aufgerissen
        let high = 0.45 + 0.55 * st(-0.35, 0.35, t.fbm(p, [9; 2], 4, 0.6, 8));
        let rim = st(0.20, 0.03, b - a) * high;
        let torn = st(0.030, 0.008, b - a) * st(-0.15, 0.15, t.fbm(p, [7; 2], 3, 0.5, 9));
        let small = st(0.10, 0.02, d - c) * (1.0 - rim) * (0.3 + 0.5 * l.wear);
        // Abgenutzt = der Schlamm darunter kommt durch
        let silt = st(0.05, 0.55, t.fbm(p, [5; 2], 6, 0.62, 10) + 0.5 * l.wear - 0.25 - 0.4 * rim);
        let grown = 1.0 + 0.10 * big + 0.14 * mid + 0.10 * fine;
        let c = mix(tone * (0.80 + 0.12 * id), V(0.86, 0.86, 0.84), 0.75 * rim) * grown;
        let c = mix(c, V(0.33, 0.245, 0.165) * (1.0 + 0.4 * mid), 0.60 * silt);
        let c = c * (1.0 - 0.55 * torn) * (1.0 - 0.22 * small);
        let h = 0.24 + 0.52 * rim + 0.10 * mid * (0.4 + rim) + 0.10 * big + 0.05 * id + 0.02 * fine;
        Texel::new(c, h - 0.30 * torn - 0.06 * small, 0.74 + 0.12 * silt + 0.10 * rim - 0.10 * fine)
    })
}
/// Fließende Glut: dünne Haut, die reißt und treibt. Die Maske leuchtet, am hellsten in den Rissen
pub fn magma(l: &Look) -> Surface {
    let (t, tone) = (l.tile(194), l.tone(0.034, 0.029, 0.028));
    Surface::new(l.px, 4.0, 0.110, |p| {
        // Stark verwirbelt, die Schollen treiben auseinander
        let q = t.warp(t.warp(p, 2, 0.16, 1), 7, 0.045, 2);
        let ((a, b, id), (c, d, k)) = (t.cells(q, 6, 3), t.cells(q, 17, 4));
        let (big, mid, fine) =
            (t.fbm(q, [3; 2], 5, 0.56, 5), t.billow(p, [28; 2], 5, 0.62, 6), t.fbm(p, [150; 2], 3, 0.6, 7));
        // Abgenutzt = erkaltet: Die Haut schließt sich
        let open = 0.24 - 0.16 * l.wear + 0.34 * big;
        let rag = 0.05 * mid + 0.03 * fine;
        let (wide, thin) = (st(open + 0.06, open - 0.06, b - a + rag), st(0.10, 0.02, d - c + rag));
        let thin = thin * st(-0.10, 0.30, big + 0.4 * (k - 0.5));
        // In den offenen Stellen schwimmen Schlieren aus dunkler Haut
        let film = st(-0.05, 0.40, t.fbm(t.warp(q, 9, 0.03, 8), [6, 22], 5, 0.6, 9)) * 0.75;
        let hot = (wide * (1.0 - film)).max(0.7 * thin);
        // Die Haut selbst glimmt noch nahe am Rand
        let ember = st(open + 0.30, open, b - a) * 0.10 * (1.0 + mid);
        let fold = ((q.y * 11.0 + 2.2 * t.fbm(q, [5; 2], 3, 0.5, 10) + (id * 7.0).floor()) * TAU).sin() * 0.5 + 0.5;
        let skin = tone * (0.75 + 0.5 * id + 0.5 * mid + 0.4 * fine + 0.25 * fold);
        let c1 = mix(skin, V(0.42, 0.10, 0.018), 0.8 * hot);
        let h = 0.42 + 0.20 * st(0.0, 0.5, b - a) + 0.15 * fold + 0.12 * mid + 0.06 * fine + 0.10 * id;
        let glow = (hot + ember * (1.0 - hot)).clamp(0.0, 1.0);
        Texel { mask: glow, ..Texel::new(c1.max(Vec3::ZERO), h + (0.20 - h) * hot, 0.70 + 0.12 * fine - 0.25 * hot) }
    })
}

//! Blech mit einer Haut: Lack, Rost, Email, Anlauf. Jede geht dort zuerst ab, wo man hinfasst.
use crate::{
    Look,
    metal::{blend, metal, rust, scratches},
};
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, mix, st};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Lackiertes Blech, abgegriffen: erst stumpf, dann Grundierung, dann blankes Metall, kaum Rost
pub fn metal_worn(l: &Look) -> Surface {
    let (t, tone) = (l.tile(161), l.tone(0.235, 0.145, 0.032));
    Surface::new(l.px, 1.5, 0.0016, |p| {
        // Spritzlack hat eine Haut wie eine Orange
        let (peel, big) = (t.fbm(p, [120; 2], 2, 0.5, 1), t.fbm(p, [4; 2], 6, 0.6, 2));
        // Gescheuert wird in Zügen: lang in einer Richtung, und in Schüben
        let q = Vec2::new(p.x + p.y, p.y);
        let drag = t.fbm(q, [4, 60], 4, 0.62, 3) + 0.5 * t.fbm(p, [70, 5], 3, 0.6, 4);
        let patch = t.fbm(t.warp(p, 6, 0.05, 5), [5; 2], 6, 0.58, 6);
        let worn = patch + 0.30 * drag + 0.10 * t.fbm(p, [170; 2], 2, 0.6, 7) + 0.70 * l.wear;
        let chip = t.fbm(t.warp(p, 40, 0.006, 8), [22; 2], 4, 0.55, 9) + 0.30 * patch + 0.22 * l.wear;
        let chip = st(0.50, 0.515, chip);
        let s = scratches(t, p, l);
        let primer = st(0.60, 0.64, worn).max(st(0.35, 0.60, s)).max(chip);
        let bare = st(0.70, 0.76, worn).max(st(0.70, 0.95, s)).max(0.8 * chip);
        let dull = st(0.20, 0.62, worn);
        let c = mix(tone * (1.0 + 0.10 * big + 0.03 * peel), tone * V(1.20, 1.22, 1.30), 0.5 * dull);
        let coat = Texel::new(c, 0.76 + 0.05 * peel, 0.26 + 0.26 * dull + 0.03 * peel);
        let coat = blend(coat, Texel::new(V(0.33, 0.125, 0.085) * (1.0 + 0.2 * drag), 0.58, 0.72), primer);
        let steel = metal(V(0.42, 0.415, 0.41) * (1.0 + 0.14 * drag), 0.40 + 0.05 * drag, 0.32 + 0.10 * drag);
        // In den ältesten Stellen setzt Flugrost an
        let bloom = st(0.92, 1.25, worn + 0.25 * big) * 0.75;
        blend(coat, blend(steel, Texel { h: 0.44, ..rust(t, p) }, bloom), bare)
    })
}
/// Rost, der in Schichten abplatzt: schwarze Haut, orange Kanten, darunter Narben
pub fn rust_flaking(l: &Look) -> Surface {
    let (t, tone) = (l.tile(162), l.tone(0.115, 0.050, 0.028));
    Surface::new(l.px, 1.4, 0.0085, |p| {
        let q = t.warp(t.warp(p, 5, 0.040, 1), 28, 0.0080, 2);
        let (big, mid, fine) =
            (t.fbm(p, [4; 2], 5, 0.58, 3), t.billow(p, [26; 2], 4, 0.6, 4), t.fbm(p, [150; 2], 3, 0.62, 5));
        // Drei Häute übereinander, jede hat ihre eigenen Löcher
        let (mut h, mut c) = (0.10 + 0.12 * mid + 0.05 * fine, V(0.175, 0.070, 0.026) * (1.0 + 0.5 * mid + 0.4 * fine));
        for (k, (f, high)) in [(9, 0.24), (6, 0.46), (4, 0.70)].into_iter().enumerate() {
            let k = k as u32;
            let hole = t.fbm(q, [f; 2], 6, 0.56, 10 + k) + 0.18 * big;
            let cut = 0.24 - 0.40 * l.wear + 0.04 * k as f32;
            let on = st(cut + 0.008, cut - 0.008, hole);
            if on > 0.0 {
                // Der Rand steht hoch, unter ihm leuchtet frischer Rost
                let edge = st(cut - 0.13, cut, hole);
                let skin = tone * (0.55 + 0.30 * k as f32) * (1.0 + 0.45 * big + 0.30 * mid + 0.30 * fine);
                let skin = mix(skin, V(0.32, 0.125, 0.035) * (1.0 + 0.4 * fine), 0.70 * edge * edge);
                let up = high + 0.12 * edge + 0.05 * mid + 0.03 * fine;
                (h, c) = (h + (up - h) * on, mix(c, skin, on));
            } else {
                // Schatten der Haut auf dem Grund daneben
                c *= 1.0 - 0.35 * st(cut + 0.07, cut + 0.008, hole);
            }
        }
        let dust = st(0.20, 0.60, t.fbm(p, [7; 2], 6, 0.62, 20)) * 0.6;
        Texel::new(mix(c, V(0.40, 0.19, 0.065), dust * 0.6), h, 0.90 - 0.10 * st(0.0, -0.4, big))
    })
}
/// Messing: warm und gegossen, braun angelaufen, wo keine Hand hinkommt
pub fn brass(l: &Look) -> Surface {
    let (t, tone) = (l.tile(163), l.tone(0.80, 0.56, 0.22));
    Surface::new(l.px, 0.8, 0.0009, |p| {
        let (big, mid) = (t.fbm(t.warp(p, 4, 0.06, 1), [4; 2], 7, 0.6, 2), t.fbm(p, [30; 2], 4, 0.6, 3));
        let (fine, s) = (t.fbm(p, [160; 2], 3, 0.6, 4), scratches(t, p, l));
        let tarnish = st(-0.55, 0.45, big + 0.25 * mid + 1.1 * l.wear - 0.55);
        // Wischspuren vom Putzen, im Kreis
        let (a, _, id) = t.cells(p, 7, 5);
        let swirl = (((a * 46.0 + id * 9.0 + 0.6 * mid) * std::f32::consts::TAU).sin() * 0.5 + 0.5).powi(3);
        let c = mix(tone, tone * V(0.40, 0.31, 0.27), 0.85 * tarnish) * (1.0 + 0.08 * mid + 0.05 * fine);
        let pit = st(0.34, 0.55, t.fbm(p, [55; 2], 3, 0.5, 6)) * l.wear;
        let rough = 0.15 + 0.26 * tarnish + 0.05 * swirl * (1.0 - tarnish) + 0.05 * mid + 0.14 * s;
        let m = metal(c, 0.6 + 0.08 * big + 0.06 * mid - 0.10 * s - 0.30 * pit + 0.02 * swirl, rough);
        // Grünspan nur in den Narben
        let green = Texel::new(V(0.120, 0.270, 0.190) * (1.0 + 0.4 * fine), m.h + 0.05, 0.92);
        blend(m, green, 0.8 * pit * st(0.05, 0.40, big))
    })
}
/// Silber, schwarz angelaufen, von Berührung blank gehalten
pub fn silver_tarnished(l: &Look) -> Surface {
    let (t, tone) = (l.tile(164), l.tone(0.92, 0.90, 0.86));
    Surface::new(l.px, 0.5, 0.0007, |p| {
        let (big, mid) = (t.fbm(t.warp(p, 3, 0.10, 1), [3; 2], 7, 0.62, 2), t.fbm(p, [26; 2], 5, 0.62, 3));
        let (fine, s) = (t.fbm(p, [150; 2], 3, 0.6, 4), scratches(t, p, l));
        // Erst gelb, dann blau und braun, am Ende fast schwarz
        let k = (0.5 + 1.0 * big + 0.35 * mid + 1.1 * (l.wear - 0.5)).clamp(0.0, 1.0);
        let c = mix(tone, V(0.72, 0.54, 0.30), st(0.10, 0.42, k));
        let c = mix(c, V(0.24, 0.17, 0.17), st(0.38, 0.70, k));
        let c = mix(c, V(0.045, 0.042, 0.050), st(0.66, 0.98, k));
        let c = mix(c, tone * 0.85, 0.7 * s) * (1.0 + 0.05 * fine);
        // Leicht gehämmert
        let (a, b, id) = t.cells(t.warp(p, 9, 0.010, 5), 11, 6);
        let dish = 0.16 * (a * a).min(b * b);
        let h = 0.5 + dish + 0.05 * id + 0.05 * mid + 0.03 * fine - 0.10 * s;
        metal(c, h, 0.12 + 0.30 * k + 0.05 * mid + 0.10 * s * (1.0 - k))
    })
}
/// Email auf Eisen: Glas, das abspringt, um jede Stelle ein Hof aus Rost
pub fn enamel(l: &Look) -> Surface {
    let (t, tone) = (l.tile(165), l.tone(0.70, 0.69, 0.64));
    Surface::new(l.px, 1.0, 0.0028, |p| {
        let q = t.warp(p, 26, 0.0090, 1);
        let (a, _, id) = t.cells(q, 9, 2);
        let (big, mid, fine) =
            (t.fbm(p, [4; 2], 5, 0.6, 3), t.fbm(p, [24; 2], 4, 0.6, 4), t.fbm(p, [140; 2], 3, 0.6, 5));
        // Ein Schlag trifft eine Stelle: Sie ist rund und hat muschelige Stufen
        let hit = st(0.92 - 0.75 * l.wear, 0.95 - 0.75 * l.wear, id + 0.10 * big);
        let r = (0.07 + 0.22 * (id * 37.0 % 1.0) * (0.4 + l.wear)) * hit;
        let far = a + 0.05 * mid;
        let gone = if r > 0.0 { st(r, r * 0.94, far) } else { 0.0 };
        let ground = if r > 0.0 { st(r * 1.32, r * 1.26, far) } else { 0.0 };
        let halo = if r > 0.0 { st(r * 2.6, r * 1.2, far + 0.05 * fine) } else { 0.0 };
        // Rost läuft senkrecht herab, wo es darüber abgeplatzt ist
        let run = st(0.10, 0.55, t.fbm(p, [22, 2], 5, 0.6, 6) + 0.2 * big) * l.wear;
        let craze = st(0.030, 0.008, {
            let (a, b, _) = t.cells(t.warp(p, 18, 0.005, 7), 44, 8);
            b - a
        }) * st(-0.1, 0.35, t.fbm(p, [5; 2], 4, 0.6, 9))
            * l.wear;
        let wave = t.fbm(p, [12; 2], 2, 0.5, 10);
        let c = tone * (1.0 + 0.05 * big + 0.02 * fine) * (1.0 - 0.38 * craze);
        let c = mix(c, c * V(0.92, 0.62, 0.36), (0.75 * halo + 0.45 * run).min(0.9));
        let glass = Texel::new(c, 0.80 + 0.04 * wave - 0.05 * craze, 0.07 + 0.22 * halo + 0.16 * run);
        // Zuerst kommt der dunkle Grund, darunter das Eisen
        let glass = blend(glass, Texel::new(V(0.030, 0.034, 0.045), 0.62, 0.30), ground);
        let iron = rust(t, p);
        blend(glass, Texel { h: 0.24 + 0.22 * iron.h, ..iron }, gone)
    })
}

//! Boden unter freiem Himmel, Eis und Lava.
use crate::Look;
use glam::Vec3;
use skald_asset::make::{Surface, Texel, mix, st};
use std::f32::consts::TAU;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

pub fn sand(l: &Look) -> Surface {
    let (t, tone) = (l.tile(81), l.tone(0.44, 0.335, 0.205));
    Surface::new(l.px, 2.0, 0.030, |p| {
        let q = t.warp(p, 3, 0.055, 1);
        // Rippel: flach im Luv, steil im Lee
        let x = (q.y * 14.0 + 0.6 * t.fbm(p, [5; 2], 3, 0.5, 2)).rem_euclid(1.0);
        let ripple = if x < 0.72 { x / 0.72 } else { (1.0 - x) / 0.28 };
        let ripple = st(0.0, 1.0, ripple) * (0.6 + 0.4 * st(-0.4, 0.3, t.fbm(p, [4; 2], 3, 0.5, 3)));
        let (big, grain) = (t.fbm(p, [3; 2], 4, 0.55, 4), t.cells(p, 330, 5));
        let c = tone * (0.86 + 0.16 * ripple + 0.12 * big + 0.26 * (grain.2 - 0.5));
        let c = mix(c, V(0.12, 0.09, 0.06), 0.7 * st(0.955, 0.965, grain.2));
        Texel::new(c, 0.55 * ripple + 0.35 * big + 0.05 * grain.2, 0.93)
    })
}
pub fn gravel(l: &Look) -> Surface {
    let (t, tone) = (l.tile(82), l.tone(0.27, 0.255, 0.235));
    Surface::new(l.px, 1.2, 0.040, |p| {
        let q = t.warp(p, 18, 0.006, 1);
        let fine = t.fbm(p, [140; 2], 3, 0.6, 2);
        // Lagen von Steinen, die oberste gewinnt
        let (mut h, mut c) = (0.10 + 0.05 * fine, tone * 0.22);
        for (k, (n, keep, big)) in [(52, 0.0, 0.30), (30, 0.30, 0.42), (17, 0.55, 0.62)].into_iter().enumerate() {
            let (a, b, id) = t.cells(q + 0.013 * k as f32, n, 10 + k as u32);
            if id < keep {
                continue;
            }
            // Kantig: der Abstand zum Nachbarn formt den Rand
            let r = st(0.02, 0.42, b - a);
            let top = big * (0.30 + 0.70 * r) + 0.16 * (id * 13.0 % 1.0) + 0.02 * fine;
            if r > 0.05 && top > h {
                let k = id * 37.0 % 1.0;
                let own = mix(V(0.85, 0.90, 1.0), V(1.25, 1.05, 0.80), k) * (0.55 + 0.95 * (id * 61.0 % 1.0));
                (h, c) = (top, tone * own * (0.45 + 0.55 * r) * (1.0 + 0.25 * fine));
            }
        }
        Texel::new(c, h, 0.88)
    })
}
pub fn mud(l: &Look) -> Surface {
    let (t, tone) = (l.tile(83), l.tone(0.115, 0.076, 0.045));
    Surface::new(l.px, 2.0, 0.050, |p| {
        let q = t.warp(p, 5, 0.05, 1);
        let (lump, fine, big) =
            (t.billow(q, [11; 2], 5, 0.55, 2), t.fbm(p, [90; 2], 4, 0.6, 3), t.fbm(p, [3; 2], 4, 0.5, 4));
        let h = 0.5 + 0.35 * big + 0.28 * lump + 0.06 * fine;
        let level = 0.30 + 0.14 * l.wear;
        let water = st(level + 0.03, level - 0.03, h);
        let damp = st(level + 0.35, level, h);
        let c = tone * (1.15 + 0.35 * lump + 0.25 * fine) * (1.0 - 0.50 * damp);
        Texel::new(mix(c, V(0.030, 0.022, 0.014), water), h.max(level), 0.80 - 0.42 * damp - 0.34 * water)
    })
}
pub fn mud_cracked(l: &Look) -> Surface {
    let (t, tone) = (l.tile(84), l.tone(0.37, 0.28, 0.195));
    Surface::new(l.px, 1.6, 0.032, |p| {
        let q = t.warp(t.warp(p, 6, 0.028, 1), 24, 0.006, 2);
        let ((a, b, id), (c, d, _)) = (t.cells(q, 9, 3), t.cells(q, 27, 4));
        let wide = 0.03 + 0.11 * l.wear;
        let edge = b - a;
        let on = st(wide * 0.4, wide, edge);
        let hair = st(0.05, 0.01, d - c) * 0.4 * on;
        let (big, fine) = (t.fbm(p, [5; 2], 5, 0.6, 5), t.fbm(p, [110; 2], 4, 0.6, 6));
        // Die Platten wölben sich am Rand auf
        let curl = 0.30 * st(0.45, wide, edge);
        let k = tone * (0.88 + 0.28 * (id - 0.5) + 0.22 * big + 0.16 * fine) * (1.0 - 0.5 * hair);
        let h = 0.50 + curl + 0.12 * (id * 9.0 % 1.0) + 0.05 * fine + 0.05 * big - 0.25 * hair;
        Texel::new(mix(tone * 0.13, k, on), 0.05 + (h - 0.05) * on, 0.93)
    })
}
pub fn ice(l: &Look) -> Surface {
    let (t, tone) = (l.tile(85), l.tone(0.26, 0.44, 0.52));
    Surface::new(l.px, 3.0, 0.010, |p| {
        let q = t.warp(t.warp(p, 3, 0.10, 1), 13, 0.018, 2);
        let line = |f: i32, s: u32, w: f32| st(1.0 - w, 1.0, t.ridge(q, [f, f], 3, 0.32, s));
        let (deep, thin) = (line(2, 3, 0.05), line(5, 4, 0.035) * st(-0.2, 0.3, t.fbm(p, [3; 2], 3, 0.5, 5)));
        // Neben dem Riss ist das Eis milchig
        let milk = line(2, 3, 0.40) * 0.35 + 0.25 * st(-0.1, 0.6, t.fbm(q, [4; 2], 6, 0.6, 6));
        let (a, _, id) = t.cells(p, 46, 7);
        let bubble = st(0.16, 0.12, a / (0.3 + id)) * st(0.70, 0.76, id) * st(0.0, 0.3, t.fbm(p, [4; 2], 3, 0.5, 8));
        let snow = st(0.30, 0.62, t.fbm(p, [5; 2], 6, 0.6, 9)) * l.wear;
        let white = (deep * 0.9 + thin * 0.55 + milk + 0.5 * bubble).min(1.0);
        let c = mix(tone * (0.30 + 0.35 * t.fbm(q, [3; 2], 4, 0.5, 10).abs()), V(0.72, 0.82, 0.88), white * 0.75);
        let h = 0.5 + 0.12 * t.fbm(p, [4; 2], 3, 0.5, 11) - 0.35 * deep - 0.15 * thin + 0.35 * snow;
        Texel::new(mix(c, V(0.86, 0.90, 0.95), snow), h, 0.06 + 0.10 * white + 0.65 * snow)
    })
}
pub fn lava(l: &Look) -> Surface {
    let (t, tone) = (l.tile(86), l.tone(0.030, 0.027, 0.027));
    Surface::new(l.px, 3.0, 0.120, |p| {
        let q = t.warp(t.warp(p, 4, 0.06, 1), 15, 0.012, 2);
        let (a, b, id) = t.cells(q, 7, 3);
        let edge = b - a;
        let hot =
            st(0.14, 0.02, edge + 0.05 * t.fbm(p, [40; 2], 3, 0.6, 4)) * st(-0.35, 0.25, t.fbm(p, [3; 2], 3, 0.5, 5));
        // Stricklava: Wülste quer zum Fluss
        let rope = ((q.y * 9.0 + 1.5 * t.fbm(q, [4; 2], 3, 0.5, 6) + (id * 5.0).floor()) * TAU).sin() * 0.5 + 0.5;
        let (fine, crust) = (t.fbm(p, [80; 2], 4, 0.62, 7), t.billow(p, [24; 2], 4, 0.6, 8));
        let h = 0.40 * st(0.0, 0.35, edge) + 0.18 * rope + 0.14 * crust + 0.08 * fine + 0.2 * id;
        let c = tone * (0.7 + 0.6 * crust + 0.5 * fine + 0.35 * rope + 0.5 * id);
        Texel { mask: hot, ..Texel::new(c.max(Vec3::ZERO), h * (1.0 - 0.6 * hot), 0.72 + 0.15 * fine) }
    })
}

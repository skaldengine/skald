//! Boden: Erde mit Steinchen und Moos.
use glam::Vec3;
use skald_asset::make::{Surface, Texel, Tile, mix, st};

pub fn earth() -> Surface {
    let v = Vec3::new;
    let t = Tile(3);
    Surface::new(1024, 1.5, 0.06, |p| {
        let q = t.warp(p, 5, 0.05, 0);
        let (lump, fine) = (t.billow(q, [13; 2], 6, 0.6, 2), t.billow(p, [90; 2], 3, 0.6, 5));
        let (mut stone, mut tone) = (0.0f32, 0.0);
        for (n, keep, r) in [(15, 0.72, 0.42), (37, 0.62, 0.40), (88, 0.55, 0.38)] {
            let (c, _, id) = t.cells(q, n, n as u32);
            let s = (1.0 - ((c + 0.06 * fine) / r).powi(2)).max(0.0).sqrt() * 17.0 / n as f32;
            if id > keep && s > stone {
                (stone, tone) = (s, id * 7.0 % 1.0);
            }
        }
        let on = st(0.02, 0.10, stone);
        let h = 0.4 * lump + 0.1 * fine + 0.7 * stone + 0.25 * t.fbm(p, [3; 2], 4, 0.5, 8);
        let wet = st(0.25, -0.1, h) * (1.0 - on);
        let earth = mix(v(0.042, 0.027, 0.017), v(0.165, 0.110, 0.068), 0.45 + 0.6 * lump + 0.25 * fine);
        let c = mix(earth, mix(v(0.085, 0.078, 0.070), v(0.30, 0.27, 0.235), tone), on * 0.95);
        Texel::new(c * (1.0 - 0.4 * wet), h, 0.9 - 0.3 * wet)
    })
}
pub fn moss() -> Surface {
    let v = Vec3::new;
    let t = Tile(9);
    Surface::new(512, 0.6, 0.03, |p| {
        let q = t.warp(p, 7, 0.03, 0);
        let ((a, _, id), (b, _, _)) = (t.cells(q, 13, 1), t.cells(p, 90, 2));
        let fuzz = t.fbm(p, [70; 2], 3, 0.6, 3);
        let h = 0.6 * (1.0 - a * a) + 0.2 * (1.0 - b) + 0.2 * fuzz + 0.25 * t.fbm(p, [4; 2], 3, 0.5, 5);
        let c = mix(v(0.020, 0.034, 0.009), v(0.135, 0.185, 0.034), h * 0.9 - 0.05 + 0.2 * fuzz);
        Texel::new(mix(c, v(0.19, 0.17, 0.05), 0.35 * st(0.7, 1.0, id)), h, 0.95)
    })
}

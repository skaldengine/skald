//! Holz und Stoff.
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, rnd, st};
use std::f32::consts::TAU;

pub fn wood() -> Surface {
    let v = Vec3::new;
    // Fasern laufen in v-Richtung, so erwartet es `grain = true`
    let t = Tile(11);
    Surface::new(1024, 0.5, 0.004, |p| {
        let q = t.warp(p, 3, 0.02, 0);
        let (fibre, pore) = (t.fbm(q, [120, 5], 3, 0.6, 1), st(0.35, 0.7, t.fbm(q, [150, 9], 2, 0.5, 2)));
        let ring = (q.x * 15.0 + 1.3 * t.fbm(q, [4, 1], 3, 0.5, 3)).fract();
        let late = st(0.35, 0.95, ring) * st(1.0, 0.96, ring);
        let c = mix(v(0.44, 0.285, 0.155), v(0.235, 0.125, 0.056), late * 0.75 + 0.22 * fibre);
        Texel::new(
            c * (1.0 - 0.55 * pore),
            0.5 + 0.18 * fibre - 0.2 * late - 0.5 * pore,
            0.52 + 0.14 * pore + 0.08 * fibre,
        )
    })
}
pub fn cloth() -> Surface {
    // Leinwandbindung
    let t = Tile(13);
    Surface::new(512, 0.16, 0.0016, |p| {
        let q = (p + 0.0012 * Vec2::new(t.fbm(p, [20; 2], 3, 0.5, 1), t.fbm(p, [20; 2], 3, 0.5, 2))) * 64.0;
        let (i, f) = (q.floor(), q - q.floor() - 0.5);
        let over = if (i.x + i.y) as i32 & 1 == 0 { 1.0 } else { -1.0 };
        let round = |a: f32| (1.0 - (a / 0.48).powi(2)).max(0.0).sqrt();
        let (a, b) = (
            round(f.x) * (0.6 + 0.4 * (f.y * TAU / 2.0).cos() * over),
            round(f.y) * (0.6 - 0.4 * (f.x * TAU / 2.0).cos() * over),
        );
        let (h, k) = if a > b { (a, i.x) } else { (b, i.y + 99.0) };
        let tone = rnd((k as i32).rem_euclid(256), 0, 5);
        Texel::new(Vec3::splat(0.30 + 0.35 * h + 0.12 * tone + 0.10 * t.fbm(p, [3; 2], 4, 0.6, 7)), h, 0.93)
    })
}

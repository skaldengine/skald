//! Gepflasterter Boden: Kopfstein und große Platten.
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, rnd, st};

/// Kopfsteinpflaster: gerundete Steine in versetzten Reihen, Erde und Feuchte in den Fugen
pub fn cobble() -> Surface {
    let (t, v) = (Tile(31), Vec3::new);
    Surface::new(1024, 2.0, 0.045, |p| {
        const N: i32 = 14;
        let w = t.warp(p, 7, 0.012, 0);
        let row = (w.y * N as f32).floor();
        let x = w.x * N as f32 + 0.5 * (row as i32 & 1) as f32 + 0.3 * rnd(row as i32, 1, 5);
        let cell = Vec2::new(x.floor().rem_euclid(N as f32), row.rem_euclid(N as f32));
        let f = Vec2::new(x - x.floor(), w.y * N as f32 - row) - 0.5;
        let id = |k: i32| rnd(cell.x as i32 + 40 * k, cell.y as i32, 9);
        // Abstand zum Rand eines gerundeten Rechtecks
        let half = Vec2::new(0.43 - 0.06 * id(1), 0.42 - 0.05 * id(2));
        let q = (f.abs() - half + 0.17).max(Vec2::ZERO);
        let d = 0.17 - q.length() + 0.02 * t.fbm(p, [40; 2], 3, 0.6, 3);
        let dome = st(-0.02, 0.24, d).powf(0.6);
        let (grain, big) = (t.fbm(p, [90; 2], 4, 0.6, 4), t.fbm(p, [5; 2], 4, 0.5, 6));
        let h = dome * (0.72 + 0.22 * id(3)) + 0.06 * grain * dome + 0.10 * (1.0 - dome) * grain;
        let warm = mix(v(0.115, 0.108, 0.102), v(0.255, 0.235, 0.210), id(4) + 0.25 * grain);
        let stone = mix(warm, v(0.150, 0.165, 0.180), if id(5) > 0.7 { 0.8 } else { 0.0 });
        let joint = mix(v(0.040, 0.030, 0.020), v(0.055, 0.070, 0.022), st(-0.1, 0.35, big));
        let on = st(0.0, 0.08, d);
        Texel::new(mix(joint, stone * (0.72 + 0.35 * dome), on), h, 0.90 - 0.34 * on * (0.6 + 0.4 * dome))
    })
}
/// Alte Steinplatten, eine je Meter bei `size = 4`, mit abgetretenen Kanten
pub fn tiles() -> Surface {
    let (t, v) = (Tile(33), Vec3::new);
    Surface::new(1024, 4.0, 0.030, |p| {
        const N: f32 = 4.0;
        let w = t.warp(p, 11, 0.004, 0) * N;
        let (cell, f) = (w.floor().rem_euclid(Vec2::splat(N)), w - w.floor() - 0.5);
        let id = |k: i32| rnd(cell.x as i32 + 11 * k, cell.y as i32, 3);
        let d = 0.5 - f.abs().max_element() + 0.012 * t.fbm(p, [36; 2], 4, 0.6, 2);
        let (big, fine) = (t.fbm(p, [6; 2], 5, 0.58, 5), t.fbm(p, [70; 2], 4, 0.6, 6));
        let on = st(0.006, 0.030, d);
        let crack = if id(1) > 0.62 { st(0.955, 0.99, t.ridge(t.warp(p, 8, 0.05, 3), [3; 2], 3, 0.4, 8)) } else { 0.0 };
        let round = st(0.0, 0.13, d);
        let h = on * (0.66 + 0.12 * id(2) + 0.12 * round + 0.10 * big + 0.05 * fine) - 0.4 * crack * on;
        let c = mix(v(0.25, 0.225, 0.19), v(0.47, 0.43, 0.365), 0.42 + 0.35 * (id(3) - 0.5) + 0.5 * big + 0.22 * fine);
        let moss = st(0.12, 0.45, t.fbm(p, [7; 2], 5, 0.6, 9)) * st(0.16, 0.0, d);
        let c = mix(c * (1.0 - 0.5 * crack), v(0.075, 0.095, 0.030), 0.75 * moss);
        Texel::new(mix(v(0.045, 0.040, 0.030), c, on), h, 0.82 - 0.12 * round + 0.1 * moss)
    })
}

//! Fels und behauener Stein.
use glam::Vec3;
use skald_asset::make::{Surface, Texel, Tile, mix, st};

pub fn rock() -> Surface {
    let v = Vec3::new;
    let t = Tile(5);
    Surface::new(1024, 4.0, 0.22, |p| {
        // Bruchstufen: gequetschte, verzerrte Zellen, Risse nur hier und da
        let q = t.warp(t.warp(p, 3, 0.10, 0), 11, 0.025, 4);
        let (a, b, id) = t.cells(q, 6, 1);
        let (c, d, id2) = t.cells(q, 17, 2);
        let open = st(-0.05, 0.35, t.fbm(p, [4; 2], 4, 0.5, 6));
        let crack = (open * st(0.07, 0.0, b - a)).max(0.5 * open * st(0.08, 0.0, d - c));
        let (big, fine) = (t.ridge(q, [5, 8], 6, 0.55, 3), t.fbm(p, [40; 2], 5, 0.6, 4));
        let h = 0.30 * id + 0.12 * id2 + 0.6 * big + 0.15 * fine - 0.35 * crack;
        let lichen = st(0.18, 0.4, t.fbm(p, [6; 2], 6, 0.62, 9)) * st(0.0, 0.25, fine + 0.12);
        let c = mix(v(0.105, 0.098, 0.090), v(0.33, 0.305, 0.27), 0.45 + 0.38 * big + 0.30 * fine + 0.25 * (id - 0.5));
        let c = mix(c, v(0.29, 0.29, 0.13), lichen * 0.6);
        Texel::new(mix(c, v(0.03, 0.026, 0.022), crack * 0.6), h, 0.86 - 0.08 * fine)
    })
}
pub fn stone() -> Surface {
    let v = Vec3::new;
    // Behauener Stein: körnig, mit Meißelspuren, Löchern und Flechten
    let t = Tile(7);
    Surface::new(1024, 1.2, 0.016, |p| {
        let (grain, _, id) = t.cells(p, 170, 1);
        let (big, fine) = (t.fbm(p, [4; 2], 6, 0.58, 2), t.fbm(p, [48; 2], 4, 0.6, 3));
        let pit = st(0.24, 0.5, t.fbm(p, [38; 2], 3, 0.55, 5));
        let chisel = st(0.35, 0.75, t.ridge(t.warp(p, 6, 0.06, 1), [9, 46], 2, 0.4, 6)) * st(-0.1, 0.3, big);
        let crack = st(0.965, 0.995, t.ridge(t.warp(p, 9, 0.04, 3), [3; 2], 3, 0.35, 8));
        let h = 0.5 + 0.35 * big + 0.16 * fine + 0.05 * id - 0.35 * pit - 0.18 * chisel - 0.6 * crack;
        let c = mix(v(0.22, 0.205, 0.185), v(0.46, 0.43, 0.385), 0.5 + 0.45 * big + 0.35 * fine)
            * (0.86 + 0.28 * id - 0.1 * grain);
        let (d, _, k) = t.cells(t.warp(p, 12, 0.03, 5), 9, 12);
        let lichen = st(0.42, 0.30, d + 0.12 * fine) * st(0.55, 0.6, k) * (0.45 + 0.55 * st(0.0, 0.3, fine + 0.1));
        let c = mix(c, mix(v(0.40, 0.39, 0.27), v(0.36, 0.24, 0.07), st(0.8, 0.9, k)), lichen * 0.7);
        Texel::new(c * (1.0 - 0.6 * pit.max(crack)), h, 0.84 + 0.08 * pit - 0.06 * id)
    })
}

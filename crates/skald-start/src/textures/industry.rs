//! Beton, Stahl, Lack und blankes Metall.
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, st};

/// Sichtbeton: Schalungsflecken, Lunker, Haarrisse, dunkle Läufer
pub fn concrete() -> Surface {
    let (t, v) = (Tile(21), Vec3::new);
    Surface::new(1024, 2.4, 0.010, |p| {
        let (big, mid) = (t.fbm(p, [3; 2], 5, 0.55, 1), t.fbm(p, [17; 2], 4, 0.55, 2));
        let fine = t.fbm(p, [110; 2], 3, 0.6, 3);
        let (d, _, id) = t.cells(t.warp(p, 20, 0.01, 1), 46, 4);
        // Lunker: runde Löcher von zwei bis sieben Millimetern Halbmesser, nur in manchen Zellen, große sind selten
        let wide = 0.04 + 0.10 * ((id - 0.80).max(0.0) / 0.20).powi(2);
        let hole = if id > 0.80 { st(wide, wide * 0.4, d) } else { 0.0 };
        let crack = st(0.972, 0.996, t.ridge(t.warp(p, 6, 0.05, 6), [2; 2], 4, 0.4, 7)) * st(-0.1, 0.25, big);
        let run = st(0.1, 0.75, t.fbm(p, [26, 2], 3, 0.5, 9)) * st(-0.2, 0.4, t.fbm(p, [3, 2], 3, 0.5, 10));
        let h = 0.6 + 0.10 * big + 0.10 * mid + 0.05 * fine - 0.55 * hole - 0.5 * crack;
        let tone = 0.5 + 0.55 * big + 0.28 * mid + 0.10 * fine;
        let c = mix(v(0.205, 0.200, 0.190), v(0.385, 0.375, 0.355), tone);
        let c = c * (1.0 - 0.30 * run) * (1.0 - 0.45 * hole.max(crack));
        Texel::new(c, h, 0.74 + 0.10 * mid + 0.12 * hole - 0.12 * run)
    })
}
/// Gewalzter Stahl mit Schleifspuren und Flecken
pub fn steel() -> Surface {
    let (t, v) = (Tile(23), Vec3::new);
    Surface::new(1024, 0.9, 0.0012, |p| {
        let brush = t.fbm(p, [3, 240], 3, 0.65, 1);
        let (big, spot) = (t.fbm(p, [4; 2], 5, 0.55, 2), t.fbm(p, [30; 2], 4, 0.6, 3));
        let stain = st(0.12, 0.5, big + 0.3 * spot);
        let scratch = st(0.93, 0.99, t.ridge(t.warp(p, 5, 0.05, 2), [5, 3], 3, 0.55, 5));
        let c = mix(v(0.30, 0.305, 0.315), v(0.45, 0.45, 0.455), 0.5 + 0.6 * brush + 0.2 * big);
        let c = mix(c, v(0.16, 0.135, 0.115), 0.55 * stain);
        let rough = 0.36 + 0.10 * brush + 0.26 * stain - 0.08 * scratch;
        Texel { metal: 1.0 - 0.45 * stain, ..Texel::new(c, 0.5 + 0.2 * brush - 0.4 * scratch, rough) }
    })
}
/// Lack auf Blech: Orangenhaut, Kratzer bis auf das Metall, Staub in den Senken. Hell, damit `tint` ihn färbt
pub fn paint() -> Surface {
    let (t, v) = (Tile(25), Vec3::new);
    Surface::new(1024, 1.1, 0.0016, |p| {
        let (peel, big) = (t.billow(p, [130; 2], 2, 0.5, 1), t.fbm(p, [4; 2], 5, 0.58, 2));
        let worn = t.fbm(t.warp(p, 9, 0.03, 1), [12; 2], 6, 0.62, 3);
        let chip = st(0.40, 0.46, worn + 0.25 * big);
        let scratch = st(0.955, 0.992, t.ridge(t.warp(p, 4, 0.08, 4), [6, 2], 3, 0.5, 6)) * st(0.0, 0.3, big);
        let bare = chip.max(scratch * 0.8);
        let dust = st(-0.1, 0.5, t.fbm(p, [7, 5], 5, 0.6, 8));
        let c = v(0.62, 0.62, 0.62) * (0.92 + 0.12 * big - 0.12 * dust);
        let metal = mix(v(0.20, 0.16, 0.13), v(0.42, 0.41, 0.40), 0.5 + worn);
        Texel {
            metal: 0.85 * bare,
            ..Texel::new(mix(c, metal, bare), 0.75 + 0.05 * peel - 0.5 * bare, 0.38 + 0.18 * dust + 0.16 * bare)
        }
    })
}
/// Poliertes Metall mit feinen Kratzern: Gold, Bronze, Kupfer entstehen durch `tint`
pub fn metal() -> Surface {
    let t = Tile(27);
    Surface::new(512, 0.4, 0.0006, |p| {
        let hair = |a: Vec2, s: u32| st(0.90, 0.99, t.ridge(t.warp(a, 3, 0.10, s), [9, 2], 2, 0.5, s + 1));
        let k = hair(p, 1).max(hair(Vec2::new(p.y, p.x), 5));
        let smear = t.fbm(p, [5; 2], 5, 0.6, 9);
        let c = Vec3::splat(0.80 + 0.12 * smear - 0.10 * k);
        Texel { metal: 1.0, ..Texel::new(c, 0.5 - 0.3 * k, 0.24 + 0.14 * smear.abs() + 0.14 * k) }
    })
}

//! Holz: Fasern laufen in v-Richtung, so erwartet es `grain = true`.
use crate::{
    Look,
    grid::{bond, herringbone},
};
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, rnd, st};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Maserung entlang y. `n`: Jahresringe je Kachel, `k`: Zufall des Bretts. Liefert späte Ringe, Fasern, Poren
pub(super) fn grain(t: Tile, p: Vec2, n: i32, k: f32) -> (f32, f32, f32) {
    let q = p + Vec2::new((k * 97.0).floor() / 97.0, (k * 41.0 % 1.0 * 89.0).floor() / 89.0);
    let bow = 1.4 * t.fbm(q, [3, 1], 3, 0.5, 81) + 0.12 * t.fbm(q, [40, 3], 2, 0.5, 82);
    let ring = (q.x * n as f32 + bow).rem_euclid(1.0);
    let late = st(0.25, 0.92, ring) * st(1.0, 0.95, ring);
    (late, t.fbm(q, [230, 7], 3, 0.6, 83), st(0.32, 0.65, t.fbm(q, [260, 14], 2, 0.5, 84)))
}
pub fn parquet(l: &Look) -> Surface {
    let (t, tone) = (l.tile(61), l.tone(0.36, 0.205, 0.098));
    Surface::new(l.px, 1.44, 0.0022, |p| {
        let b = herringbone(p, 20, 5, 1.44);
        // Im Stab läuft die Faser längs, egal wie er liegt
        let q = Vec2::new(b.at.y * 0.05 + b.rnd(1), b.at.x * 0.25);
        let (late, fibre, pore) = grain(t, q, 90, b.rnd(2));
        let c = tone * (0.72 + 0.55 * b.rnd(3)) * (1.12 - 0.34 * late + 0.16 * fibre - 0.40 * pore);
        let gap = st(0.0012, 0.0004, b.edge);
        let dull = st(-0.1, 0.4, t.fbm(p, [4; 2], 5, 0.6, 3)) * l.wear;
        let h = 0.6 + 0.12 * b.rnd(4) - 0.10 * pore - 0.05 * late - 0.5 * gap;
        Texel::new(c * (1.0 - 0.8 * gap), h, 0.24 + 0.34 * dull + 0.10 * pore)
    })
}
pub fn planks(l: &Look) -> Surface {
    let t = l.tile(62);
    let tone = l.tone(0.30, 0.175, 0.095);
    Surface::new(l.px, 1.6, 0.014, |p| {
        let b = bond(p.yx(), [1, 10], 0.0, 1.6);
        let k = b.rnd(1);
        let (late, fibre, pore) = grain(t, p, 70, k);
        // Jedes Brett ist woanders gestoßen
        let joint = (p.y + b.rnd(2)).rem_euclid(1.0);
        let edge = (b.at.y.min(1.0 - b.at.y) * 0.16).min(joint.min(1.0 - joint) * 1.6);
        let gap = st(0.0055, 0.0015, edge + 0.0012 * fibre);
        let split = st(0.93, 0.99, t.ridge(p + Vec2::new(k, 0.0), [37, 2], 2, 0.4, 5)) * l.wear;
        // Regen und Sonne machen Holz grau
        let grey = st(-0.7, 0.4, t.fbm(p, [5, 2], 5, 0.6, 6) + l.wear * 1.2 - 0.6) * 0.9;
        let fresh = tone * (0.75 + 0.5 * b.rnd(3)) * (1.15 - 0.40 * late + 0.18 * fibre);
        let old = V(0.235, 0.215, 0.190) * (0.75 + 0.45 * b.rnd(4)) * (1.10 - 0.22 * late + 0.38 * fibre);
        let mut c = mix(fresh, old, grey) * (1.0 - 0.45 * pore) * (1.0 - 0.85 * gap.max(split));
        let mut h = 0.62 + 0.16 * (b.rnd(5) - 0.5) + 0.08 * fibre + 0.10 * late * grey - 0.10 * pore;
        h -= 0.6 * gap + 0.4 * split;
        // Zwei Nägel an jedem Ende
        let d = Vec2::new((b.at.y - 0.5).abs() * 0.16 - 0.048, (joint - 0.5).abs() * 1.6 - 0.765);
        let nail = st(0.0062, 0.0050, d.length());
        c = mix(c, V(0.055, 0.035, 0.026), nail);
        h -= 0.10 * nail;
        Texel::new(c, h, 0.78 + 0.12 * grey - 0.25 * nail)
    })
}
pub fn plywood(l: &Look) -> Surface {
    let (t, tone) = (l.tile(63), l.tone(0.48, 0.325, 0.185));
    Surface::new(l.px, 1.2, 0.0012, |p| {
        let q = t.warp(p, 3, 0.05, 1);
        let (_, fibre, pore) = grain(t, p, 30, 0.0);
        // Geschält, nicht gesägt: große Schleifen
        let loops = (t.fbm(q, [3, 1], 3, 0.42, 2) * 11.0).rem_euclid(1.0);
        let late = st(0.1, 0.95, loops) * st(1.0, 0.93, loops);
        let (a, _, id) = t.cells(q, 4, 3);
        let knot = st(0.075, 0.055, a) * st(0.62, 0.66, id);
        let c = tone * (1.08 - 0.26 * late + 0.10 * fibre - 0.22 * pore);
        let c = mix(c, tone * V(0.36, 0.28, 0.22), knot * 0.85);
        let dirt = st(0.1, 0.6, t.fbm(p, [5; 2], 6, 0.6, 4)) * l.wear;
        Texel::new(c * (1.0 - 0.35 * dirt), 0.6 - 0.10 * late + 0.08 * fibre - 0.15 * pore, 0.68)
    })
}
pub fn bark(l: &Look) -> Surface {
    let (t, tone) = (l.tile(64), l.tone(0.165, 0.115, 0.078));
    Surface::new(l.px, 1.0, 0.060, |p| {
        let q = t.warp(t.warp(p, 3, 0.05, 1), 11, 0.020, 2);
        // Lange Platten, von Furchen getrennt, dazwischen Querrisse
        let ridge = t.ridge(q, [7, 2], 4, 0.50, 3);
        let across = st(0.70, 0.95, t.ridge(q, [5, 11], 2, 0.4, 4)) * st(-0.1, 0.3, ridge);
        let (mid, fine) = (t.billow(q, [22, 9], 4, 0.6, 5), t.fbm(p, [90, 40], 4, 0.62, 6));
        let h = 0.5 * st(-0.65, 0.45, ridge) + 0.16 * mid + 0.09 * fine - 0.22 * across + 0.2;
        let deep = st(0.10, 0.65, h);
        let c = mix(tone * 0.18, tone * V(1.55, 1.55, 1.6), deep * (0.75 + 0.4 * fine)) * (1.0 - 0.35 * across);
        let moss = st(0.05, 0.40, t.fbm(p, [5; 2], 6, 0.62, 7)) * l.wear * deep;
        let dot = rnd((p.x * 700.0) as i32, (p.y * 700.0) as i32, 5) * 0.2;
        Texel::new(mix(c, V(0.105, 0.135, 0.045) * (0.8 + dot), 0.75 * moss), h + 0.03 * moss, 0.95)
    })
}
trait Swap {
    fn yx(self) -> Vec2;
}
impl Swap for Vec2 {
    fn yx(self) -> Vec2 {
        Vec2::new(self.y, self.x)
    }
}

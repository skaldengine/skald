//! Metalle, blank bis verrostet.
use crate::Look;
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, st};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

pub(super) fn metal(col: Vec3, h: f32, rough: f32) -> Texel {
    Texel { metal: 1.0, ..Texel::new(col, h, rough) }
}
/// Rost: krümelig, von Orange bis fast Schwarz
pub(super) fn rust(t: Tile, p: Vec2) -> Texel {
    let (big, fine) = (t.fbm(p, [6; 2], 6, 0.62, 71), t.billow(p, [70; 2], 4, 0.62, 72));
    let c = mix(V(0.045, 0.020, 0.013), V(0.245, 0.085, 0.024), 0.5 + 0.8 * big + 0.4 * fine);
    let c = mix(c, V(0.38, 0.17, 0.05), st(0.35, 0.65, big + 0.3 * fine));
    Texel::new(c, 0.6 + 0.20 * big + 0.25 * fine, 0.94)
}
pub(super) fn blend(a: Texel, b: Texel, k: f32) -> Texel {
    let l = |a: f32, b: f32| a + (b - a) * k;
    Texel {
        col: mix(a.col, b.col, k),
        h: l(a.h, b.h),
        rough: l(a.rough, b.rough),
        metal: l(a.metal, b.metal),
        mask: l(a.mask, b.mask),
    }
}
/// Kratzer in allen Richtungen
pub(super) fn scratches(t: Tile, p: Vec2, l: &Look) -> f32 {
    let one = |a: i32, b: i32, s: u32| {
        // Ganzzahlige Scherung kachelt
        let q = Vec2::new(p.x + p.y * a as f32, p.y + p.x * b as f32);
        st(0.90, 0.99, t.ridge(q, [3, 90], 1, 0.5, s)) * st(0.15, 0.4, t.fbm(p, [7; 2], 3, 0.6, s + 1))
    };
    (one(1, 0, 73) + one(-1, 0, 75) + one(0, 0, 77)).min(1.0) * l.wear
}
pub fn brushed(l: &Look) -> Surface {
    let (t, tone) = (l.tile(51), l.tone(0.56, 0.555, 0.55));
    Surface::new(l.px, 0.8, 0.0006, |p| {
        let line = t.fbm(p, [4, 420], 2, 0.6, 1) + 0.6 * t.fbm(p, [9, 200], 2, 0.6, 2);
        let smear = t.fbm(p, [3; 2], 5, 0.6, 3);
        let s = scratches(t, p, l);
        metal(tone * (1.0 + 0.10 * line + 0.05 * smear), 0.5 + 0.35 * line - 0.4 * s, 0.30 + 0.10 * line + 0.10 * smear)
    })
}
pub fn rusty(l: &Look) -> Surface {
    let (t, tone) = (l.tile(52), l.tone(0.27, 0.26, 0.25));
    Surface::new(l.px, 1.5, 0.007, |p| {
        let r = rust(t, p);
        let q = t.warp(p, 9, 0.025, 1);
        let k = t.fbm(q, [4; 2], 7, 0.6, 2) + 0.25 * t.fbm(p, [90; 2], 3, 0.6, 3);
        let cut = 0.30 - 0.75 * l.wear;
        let base = metal(tone * (1.0 + 0.3 * t.fbm(p, [12; 2], 5, 0.6, 4)), 0.42, 0.42 + 0.15 * r.h);
        let halo = st(cut - 0.16, cut, k);
        let base =
            Texel { col: mix(base.col, V(0.16, 0.075, 0.035), 0.6 * halo), rough: base.rough + 0.25 * halo, ..base };
        blend(base, r, st(cut, cut + 0.10, k))
    })
}
pub fn painted(l: &Look) -> Surface {
    let (t, tone) = (l.tile(53), l.tone(0.075, 0.175, 0.225));
    Surface::new(l.px, 1.5, 0.005, |p| {
        let q = t.warp(p, 18, 0.010, 1);
        let k = t.fbm(q, [5; 2], 7, 0.60, 2) + 0.12 * t.fbm(p, [120; 2], 2, 0.6, 3);
        let cut = 0.55 - 0.68 * l.wear;
        let (rusted, steel) = (rust(t, p), metal(V(0.30, 0.29, 0.28), 0.30, 0.45));
        let bare = blend(steel, rusted, st(cut + 0.05, cut + 0.18, k));
        let gone = st(cut, cut + 0.012, k);
        let primer = st(cut - 0.035, cut - 0.028, k);
        let peel = 0.005 * t.billow(p, [210; 2], 2, 0.5, 4);
        // Rostfahnen laufen von den Löchern herab
        let run = st(cut - 0.32, cut, t.fbm(q, [16, 2], 5, 0.6, 5)) * l.wear;
        let c = tone * (0.95 + 0.14 * t.fbm(p, [4; 2], 5, 0.6, 6));
        let c = mix(c, c * V(1.0, 0.62, 0.42) + V(0.05, 0.018, 0.004), 0.55 * run);
        let coat = Texel::new(c, 0.70 + peel, 0.36 + 0.25 * run);
        let coat = blend(coat, Texel::new(V(0.36, 0.33, 0.29), 0.55, 0.75), primer);
        blend(coat, Texel { h: bare.h * 0.55, ..bare }, gone)
    })
}
pub fn corrugated(l: &Look) -> Surface {
    let (t, tone) = (l.tile(54), l.tone(0.50, 0.51, 0.52));
    Surface::new(l.px, 1.52, 0.030, |p| {
        let wave = (p.x * 20.0 * std::f32::consts::TAU).cos() * 0.5 + 0.5;
        let r = rust(t, p);
        let k = t.fbm(t.warp(p, 6, 0.03, 1), [9, 3], 6, 0.6, 2) + 0.25 * (0.5 - wave);
        let on = st(0.36 - 0.6 * l.wear, 0.56 - 0.6 * l.wear, k);
        let zinc = metal(tone * (0.85 + 0.25 * t.cells(p, 40, 3).2), 0.0, 0.42 + 0.12 * t.fbm(p, [8; 2], 4, 0.6, 4));
        let mut o = blend(zinc, r, on);
        // Alle halbe Kachel stoßen zwei Tafeln aneinander, darunter sitzen Nägel
        let y = (p.y * 2.0).fract();
        let lap = st(0.0, 0.004, y) * 0.06 * (1.0 - y);
        let d = Vec2::new((p.x * 5.0).fract() - 0.5, (y - 0.06) * 0.5 / 0.2);
        let nail = st(0.075, 0.055, d.length());
        o.h = 0.80 * wave + lap + 0.10 * nail + 0.03 * on * r.h;
        o.col *= 1.0 - 0.35 * st(0.02, 0.0, y);
        o
    })
}
pub fn tread_plate(l: &Look) -> Surface {
    let (t, tone) = (l.tile(55), l.tone(0.42, 0.42, 0.42));
    Surface::new(l.px, 0.6, 0.0035, |p| {
        let q = p * 12.0;
        let (i, f) = (q.floor(), q - q.floor() - 0.5);
        // Linsen, abwechselnd nach links und rechts geneigt
        let s = if (i.x + i.y) as i32 & 1 == 0 { 1.0 } else { -1.0 };
        let r = Vec2::new(f.x + s * f.y, f.y - s * f.x) * std::f32::consts::FRAC_1_SQRT_2;
        let lens = (r.x / 0.56).powi(2) + (r.y.abs() / 0.13).powf(1.6);
        let bump = st(1.0, 0.45, lens);
        let c = scratches(t, p, l);
        let grime = st(0.0, 0.5, t.fbm(p, [5; 2], 6, 0.6, 1)) * l.wear * (1.0 - bump);
        let m =
            metal(tone * (1.0 + 0.12 * t.fbm(p, [60; 2], 3, 0.6, 2)), 0.2 + 0.7 * bump - 0.05 * c, 0.42 - 0.14 * bump);
        blend(m, Texel::new(V(0.06, 0.045, 0.03), m.h, 0.9), 0.75 * grime)
    })
}
pub fn galvanized(l: &Look) -> Surface {
    let (t, tone) = (l.tile(56), l.tone(0.55, 0.57, 0.59));
    Surface::new(l.px, 1.0, 0.0004, |p| {
        let q = t.warp(p, 12, 0.025, 1);
        let ((a, b, id), (_, _, id2)) = (t.cells(q, 16, 2), t.cells(q, 37, 3));
        // Zinkblumen: jede glänzt anders
        let fern = t.ridge(q, [24, 60], 3, 0.6, 4) * 0.5;
        let tint = 0.72 + 0.34 * id + 0.14 * id2 + 0.08 * fern;
        let white = st(0.22, 0.6, t.fbm(p, [5, 3], 6, 0.6, 5)) * l.wear;
        let m = metal(tone * tint, 0.5 + 0.2 * st(0.0, 0.05, b - a), 0.30 + 0.24 * (id * 5.3 % 1.0));
        blend(m, Texel::new(V(0.52, 0.53, 0.53), 0.7 - 0.05 * a, 0.85), white * 0.8)
    })
}
pub fn copper(l: &Look) -> Surface {
    let (t, tone) = (l.tile(57), l.tone(0.62, 0.27, 0.16));
    Surface::new(l.px, 1.5, 0.004, |p| {
        let q = t.warp(p, 6, 0.04, 1);
        let k = t.fbm(q, [4, 2], 7, 0.62, 2);
        let brown = st(-0.6, 0.35, k + l.wear * 0.8);
        let m = metal(mix(tone, tone * V(0.34, 0.30, 0.28), brown), 0.4, 0.28 + 0.24 * brown);
        let crust = t.billow(p, [80; 2], 4, 0.6, 3);
        let green = mix(V(0.095, 0.26, 0.20), V(0.26, 0.46, 0.36), 0.5 + 0.8 * crust);
        let on = st(0.42 - 0.85 * l.wear, 0.62 - 0.85 * l.wear, k + 0.15 * crust);
        blend(m, Texel::new(green, 0.6 + 0.2 * crust, 0.93), on)
    })
}
pub fn hammered(l: &Look) -> Surface {
    let (t, tone) = (l.tile(58), l.tone(1.0, 0.71, 0.29));
    Surface::new(l.px, 0.4, 0.0022, |p| {
        let q = t.warp(p, 8, 0.012, 1);
        let (a, b, id) = t.cells(q, 15, 2);
        let dish = (a * a * 0.9).min(b * b);
        let s = scratches(t, p, l);
        let dirt = st(0.10, 0.0, b - a) * l.wear;
        let c = tone * (0.94 + 0.08 * id) * (1.0 - 0.65 * dirt);
        metal(c, dish + 0.15 * id - 0.05 * s, 0.17 + 0.25 * dirt + 0.12 * s + 0.06 * t.fbm(p, [40; 2], 3, 0.6, 3))
    })
}
pub fn cast_iron(l: &Look) -> Surface {
    let (t, tone) = (l.tile(59), l.tone(0.105, 0.103, 0.102));
    Surface::new(l.px, 0.8, 0.0022, |p| {
        let (grain, big) = (t.billow(p, [110; 2], 4, 0.62, 1), t.fbm(p, [6; 2], 5, 0.6, 2));
        let pit = st(0.35, 0.6, t.fbm(p, [45; 2], 3, 0.5, 3));
        let m = metal(tone * (1.0 + 0.3 * big), 0.6 + 0.3 * grain + 0.1 * big - 0.4 * pit, 0.58 + 0.10 * grain);
        blend(m, rust(t, p), st(0.45 - 0.5 * l.wear, 0.75 - 0.5 * l.wear, big + 0.3 * grain) * 0.8)
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Neu ist fast alles blank, am Ende fast alles Rost
    #[test]
    fn wear_brings_rust() {
        let share = |wear| {
            let s = rusty(&Look { px: 64, wear, ..Default::default() });
            s.px.iter().map(|t| t.metal).sum::<f32>() / s.px.len() as f32
        };
        assert!(share(0.0) > 0.8 && share(1.0) < 0.25, "{} {}", share(0.0), share(1.0));
    }
}

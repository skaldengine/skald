//! Die Textur der Fernsicht malen: Jeder Punkt fragt das Material, das dort in Wirklichkeit liegt.
use super::{
    Layer, Tri,
    chart::{Chart, facing},
    raster::raster,
    swatch::Dab,
};
use crate::texture::Plane;
use glam::{Vec2, Vec3};
use rayon::prelude::*;

/// So weit malt ein Dreieck über seinen Rand hinaus, in Punkten
const OVER: f32 = 0.75;

impl Layer {
    /// `p`: Ort im Ding, `n`: wohin die Fläche dort zeigt, `texel`: Meter je Punkt der Fernsicht
    fn at(&self, p: Vec3, n: Vec3, uv: Vec2, texel: f32) -> Dab {
        let size = self.size.max(1e-3);
        let mut d = match &self.swatch {
            // Wie fein eine Karte aufgefaltet ist, weiß hier niemand: Eine Kachel gilt als ein Meter
            Some(s) if self.uv => s.at(uv / size, texel / size),
            Some(s) => {
                let q = match facing(n) / 2 {
                    0 => Vec2::new(p.z, -p.y),
                    1 => Vec2::new(p.x, p.z),
                    _ => Vec2::new(p.x, -p.y),
                };
                s.at(q / size, texel / size)
            }
            None => [1.0; 7],
        };
        (0..3).for_each(|k| d[k] *= self.tint[k]);
        (d[4], d[5]) = (d[4] * self.rough, d[5] * self.metal);
        d
    }
}
/// Ein Punkt der Fläche: Farbe, dann Verdeckung, Rauheit, Metall
fn dab(t: &Tri, k: Vec3, texel: f32) -> ([f32; 4], [f32; 4]) {
    let mix = |v: [Vec3; 3]| v[0] * k.x + v[1] * k.y + v[2] * k.z;
    let uv = t.uv[0] * k.x + t.uv[1] * k.y + t.uv[2] * k.z;
    let ink = |c: usize| (0..3).map(|i| t.color[i][c] as f32 / 255.0 * k[i]).sum::<f32>();
    let (p, n) = (mix(t.own), t.own_face());
    let mut d = t.skin.a.at(p, n, uv, texel);
    if let Some(b) = &t.skin.b {
        let (o, k) = (b.at(p, n, uv, texel), ink(3));
        d.iter_mut().zip(o).for_each(|(a, b)| *a += (b - *a) * k);
    }
    // Der Shader hellt nach dem Zufallswert der Ecken auf. In der Fernsicht steht dort, was leuchtet: Hier wird das eine
    // schon eingerechnet und das andere wieder herausgenommen
    let shine = (0..3).map(|i| t.shine[i] * k[i]).sum::<f32>();
    let light = bright(ink(2)) / bright(shine);
    let c = [0, 1, 2].map(|i| (d[i] * t.tint[i] * light).clamp(0.0, 1.0));
    ([c[0], c[1], c[2], 0.5], [d[3], d[4], d[5], 1.0].map(|v| v.clamp(0.0, 1.0)))
}
/// Wie `object()` in material.slang
fn bright(b: f32) -> f32 {
    0.82 + (1.18 - 0.82) * b
}

/// Farbe mit Höhe, und Verdeckung, Rauheit, Metall
pub(super) fn paint(tris: &[Tri], charts: &[Chart], texel: f32, side: usize) -> [Plane; 2] {
    let one = |c: &Chart| {
        let [w, h] = c.px;
        // 2 = liegt wirklich in einem Dreieck, 1 = nur daneben
        let mut px = vec![(0u8, [0.0; 4], [0.0; 4]); w * h];
        for t in c.tris.iter().map(|t| &tris[*t as usize]) {
            raster(t.pos.map(|p| c.place(p, texel)), c.px, OVER, |x, y, k, inside| {
                let (at, rank) = (&mut px[y * w + x], 1 + inside as u8);
                if at.0 < rank {
                    let (color, orm) = dab(t, k, texel);
                    *at = (rank, color, orm);
                }
            });
        }
        px
    };
    let done: Vec<_> = charts.par_iter().map(one).collect();
    let (mut color, mut orm, mut full) =
        (vec![[0.0; 4]; side * side], vec![[0.0; 4]; side * side], vec![false; side * side]);
    for (c, px) in charts.iter().zip(done) {
        for (i, (_, a, b)) in px.into_iter().enumerate().filter(|p| p.1.0 > 0) {
            let k = (c.at[1] + i / c.px[0]) * side + c.at[0] + i % c.px[0];
            (color[k], orm[k], full[k]) = (a, b, true);
        }
    }
    fill(&mut color, &full, side);
    fill(&mut orm, &full, side);
    [color, orm].map(|px| Plane { w: side, h: side, px })
}
/// Leere Punkte bekommen die Farbe ihrer Umgebung, sonst liefe in der Ferne Schwarz hinein
fn fill(px: &mut [[f32; 4]], full: &[bool], n: usize) {
    if n < 2 {
        return;
    }
    let half = n / 2;
    let (mut small, mut some) = (vec![[0.0; 4]; half * half], vec![false; half * half]);
    for k in 0..half * half {
        let (x, y) = (k % half * 2, k / half * 2);
        let four = [y * n + x, y * n + x + 1, (y + 1) * n + x, (y + 1) * n + x + 1];
        let count = four.iter().filter(|i| full[**i]).count();
        some[k] = count > 0;
        for i in four.into_iter().filter(|i| full[*i]) {
            (0..4).for_each(|c| small[k][c] += px[i][c] / count as f32);
        }
    }
    fill(&mut small, &some, half);
    for (i, p) in px.iter_mut().enumerate().filter(|(i, _)| !full[*i]) {
        *p = small[(i / n / 2) * half + i % n / 2];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_places_take_the_colour_around_them() {
        let mut px = vec![[0.0; 4]; 64];
        let mut full = vec![false; 64];
        for k in [0, 1, 8, 9] {
            (px[k], full[k]) = ([1.0, 0.5, 0.0, 1.0], true);
        }
        fill(&mut px, &full, 8);
        assert!(px.iter().all(|p| (p[0] - 1.0).abs() < 1e-5 && (p[1] - 0.5).abs() < 1e-5));
    }
}

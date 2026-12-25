//! Kachelnde Oberflächen: aus Farbe, Höhe und Rauheit je Bildpunkt entsteht ein ganzer Satz Texturen.
use super::{file::save_signed, noise::rnd};
use crate::color::srgb;
use anyhow::Result;
use glam::{Vec2, Vec3};
use rayon::prelude::*;
use std::path::Path;

pub fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a.lerp(b, t.clamp(0.0, 1.0))
}
/// Ein Bildpunkt: Farbe (linear), Höhe, Rauheit, Metall, Maske (Glitzern oder Leuchten)
#[derive(Clone, Copy)]
pub struct Texel {
    pub col: Vec3,
    pub h: f32,
    pub rough: f32,
    pub metal: f32,
    pub mask: f32,
}
impl Texel {
    pub fn new(col: Vec3, h: f32, rough: f32) -> Self {
        Self { col, h, rough, metal: 0.0, mask: 0.0 }
    }
}
pub struct Surface {
    pub n: usize,
    /// Kachelgröße und Höhenunterschied in Metern
    pub size: f32,
    pub depth: f32,
    pub px: Vec<Texel>,
}
impl Surface {
    pub fn new(n: usize, size: f32, depth: f32, f: impl Fn(Vec2) -> Texel + Sync) -> Self {
        let px = (0..n * n)
            .into_par_iter()
            .map(|i| f(Vec2::new((i % n) as f32 + 0.5, (i / n) as f32 + 0.5) / n as f32))
            .collect();
        Self { n, size, depth, px }
    }
    /// Weichzeichnen über den Rand hinweg. r: halbe Weite in Punkten eines Bildes mit 2048 Punkten Kante
    pub fn blur(&self, a: &[f32], r: f32) -> Vec<f32> {
        let (n, w) = (self.n, ((r * self.n as f32 / 2048.0).round() as usize).clamp(1, self.n / 4));
        let rows = |a: &[f32]| -> Vec<f32> {
            // Zeilen mitteln und dabei Zeilen und Spalten vertauschen: zweimal ergibt beide Richtungen
            let mut o = vec![0.0; n * n];
            o.par_chunks_mut(n).enumerate().for_each(|(x, col)| {
                for (y, v) in col.iter_mut().enumerate() {
                    *v = a[y * n + x];
                }
                let src = col.to_vec();
                let mut s: f32 = (0..=2 * w).map(|k| src[(k + n - w) % n]).sum();
                for y in 0..n {
                    col[y] = s / (2 * w + 1) as f32;
                    s += src[(y + w + 1) % n] - src[(y + n - w) % n];
                }
            });
            o
        };
        rows(&rows(&rows(&rows(a))))
    }
    /// Alle Bilder des Satzes schreiben. Normalen und Verdeckung entstehen aus der Höhe.
    pub fn save(&self, dir: &Path, name: &str) -> Result<()> {
        let n = self.n;
        let mut s: Vec<f32> = self.px.iter().step_by(7).map(|p| p.h).collect();
        s.sort_by(f32::total_cmp);
        let (lo, hi) = (s[s.len() / 500], s[s.len() - 1 - s.len() / 500]);
        let h: Vec<f32> =
            self.px.iter().map(|p| if hi > lo { ((p.h - lo) / (hi - lo)).clamp(0.0, 1.0) } else { 0.5 }).collect();
        let k = self.depth / self.size;
        let mut occ = vec![0.0f32; n * n];
        for (r, w) in [(3.0, 0.8), (10.0, 0.9), (32.0, 0.8), (90.0, 0.5)] {
            let b = self.blur(&h, r);
            occ.par_iter_mut()
                .zip(b.par_iter().zip(&h))
                .for_each(|(o, (b, h))| *o += w * ((b - h) * k * 2048.0 / (r * 1.6)).clamp(0.0, 1.0));
        }
        let to8 = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let rgb = |k: &str, f: &(dyn Fn(usize) -> [u8; 3] + Sync)| -> Result<()> {
            let v: Vec<u8> = (0..n * n).into_par_iter().flat_map_iter(f).collect();
            save_signed(&dir.join(format!("{name}_{k}.png")), n as u32, n as u32, 3, &v)
        };
        // Leichtes Rauschen gegen Farbstufen
        let base = |i: usize| (self.px[i].col + (rnd(i as i32, 0, 1) - 0.5) / 512.0).to_array().map(|c| to8(srgb(c)));
        let norm = |i: usize| {
            let (x, y) = (i % n, i / n);
            let g = Vec2::new(
                h[y * n + (x + 1) % n] - h[y * n + (x + n - 1) % n],
                h[(y + 1) % n * n + x] - h[(y + n - 1) % n * n + x],
            ) * k
                * n as f32
                / 2.0;
            let v = Vec3::new(-g.x, -g.y, 1.0).normalize() * 0.5 + 0.5;
            [to8(v.x), to8(v.y), 255]
        };
        let orm = |i: usize| [to8((1.0 - occ[i] * 0.6).max(0.12)), to8(self.px[i].rough), to8(self.px[i].metal)];
        let grey = |k: &str, f: &(dyn Fn(usize) -> u8 + Sync)| {
            save_signed(
                &dir.join(format!("{name}_{k}.png")),
                n as u32,
                n as u32,
                1,
                &(0..n * n).into_par_iter().map(f).collect::<Vec<_>>(),
            )
        };
        let shines = self.px.iter().any(|p| p.mask > 0.0);
        // Jede Datei packt nur ein Kern. Nacheinander wäre das der größte Teil der Wartezeit
        let all: [&(dyn Fn() -> Result<()> + Sync); 5] = [
            &|| rgb("base", &base),
            &|| rgb("norm", &norm),
            &|| rgb("orm", &orm),
            &|| grey("height", &|i| to8(h[i])),
            &|| if shines { grey("mask", &|i| to8(self.px[i].mask)) } else { Ok(()) },
        ];
        all.par_iter().try_for_each(|f| f())
    }
}

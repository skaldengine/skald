//! Bilder im Speicher: laden, verkleinern, mitteln.
use crate::color::linear;
use anyhow::{Context, Result};
use rayon::prelude::*;
use std::path::Path;

/// Gleitkomma-Bild mit vier Kanälen, linear.
#[derive(Clone)]
pub struct Plane {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f32; 4]>,
}

impl Plane {
    pub fn load(path: &Path, srgb: bool) -> Result<Self> {
        let mut r = image::ImageReader::open(path).with_context(|| format!("{} is missing", path.display()))?;
        r.no_limits();
        let img = r.decode()?.into_rgba32f();
        let (w, h) = (img.width() as usize, img.height() as usize);
        let px = img
            .into_raw()
            .par_chunks_exact(4)
            .map(|p| if srgb { [linear(p[0]), linear(p[1]), linear(p[2]), p[3]] } else { [p[0], p[1], p[2], p[3]] })
            .collect();
        Ok(Self { w, h, px })
    }
    pub(super) fn map(&self, f: impl Fn(&[f32; 4]) -> [f32; 4] + Sync + Send) -> Self {
        Self { w: self.w, h: self.h, px: self.px.par_iter().map(f).collect() }
    }
    /// Halb so groß, je vier Bildpunkte gemittelt
    fn half(&self) -> Self {
        let (w, h) = ((self.w / 2).max(1), (self.h / 2).max(1));
        let px = (0..w * h)
            .into_par_iter()
            .map(|i| {
                let (x, y) = (i % w * 2, i / w * 2);
                let mut s = [0.0; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let p = self.px[(y + dy).min(self.h - 1) * self.w + (x + dx).min(self.w - 1)];
                    for k in 0..4 {
                        s[k] += p[k] * 0.25;
                    }
                }
                s
            })
            .collect();
        Self { w, h, px }
    }
    /// Alle Mip-Stufen, das Bild selbst zuerst
    pub(super) fn chain(self) -> Vec<Self> {
        let mut v = vec![self];
        while v.last().unwrap().w > 4 && v.last().unwrap().h > 4 {
            let n = v.last().unwrap().half();
            v.push(n);
        }
        v
    }
    pub(super) fn mean(&self) -> [f32; 4] {
        let mut s = [0.0f64; 4];
        for p in &self.px {
            for k in 0..4 {
                s[k] += p[k] as f64;
            }
        }
        s.map(|v| (v / self.px.len() as f64) as f32)
    }
}

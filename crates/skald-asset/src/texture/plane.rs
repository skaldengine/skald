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

fn open(path: &Path) -> Result<image::ImageReader<std::io::BufReader<std::fs::File>>> {
    let mut r = image::ImageReader::open(path).with_context(|| format!("{} is missing", path.display()))?;
    r.no_limits();
    Ok(r)
}
fn decode(path: &Path) -> Result<image::DynamicImage> {
    open(path)?.decode().with_context(|| format!("{} cannot be read", path.display()))
}

impl Plane {
    /// Breite und Höhe, ohne das Bild zu lesen
    pub(super) fn size(path: &Path) -> Result<[usize; 2]> {
        let (w, h) = open(path)?.into_dimensions().with_context(|| format!("{} cannot be read", path.display()))?;
        Ok([w as usize, h as usize])
    }
    pub fn load(path: &Path, srgb: bool) -> Result<Self> {
        // 16 Bit fassen auch jedes Bild mit 8 Bit genau und brauchen nur halb so viel Platz wie Gleitkomma
        let img = decode(path)?.into_rgba16();
        let (w, h) = (img.width() as usize, img.height() as usize);
        let px = img
            .into_raw()
            .par_chunks_exact(4)
            .map(|p| {
                let [r, g, b, a] = [p[0], p[1], p[2], p[3]].map(|v| v as f32 / 65535.0);
                if srgb { [linear(r), linear(g), linear(b), a] } else { [r, g, b, a] }
            })
            .collect();
        Ok(Self { w, h, px })
    }
    /// Den ersten Kanal eines anderen, gleich großen Bildes in den vierten legen
    pub(super) fn fill_alpha(&mut self, path: &Path) -> Result<()> {
        let img = decode(path)?.into_rgba16().into_raw();
        self.px.par_iter_mut().zip(img.par_chunks_exact(4)).for_each(|(p, v)| p[3] = v[0] as f32 / 65535.0);
        Ok(())
    }
    pub(super) fn each(&mut self, f: impl Fn(&mut [f32; 4]) + Sync + Send) {
        self.px.par_iter_mut().for_each(f);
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

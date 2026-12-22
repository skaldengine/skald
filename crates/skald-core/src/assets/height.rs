//! Höhenkarte des Geländes: laden und an jeder Stelle Höhe und Neigung abfragen.
use crate::files;
use anyhow::{Result, ensure};
use glam::Vec3;
use std::path::Path;

/// Höhenkarte des Geländes für Physik und Platzierung.
pub struct Height {
    pub n: usize,
    pub min: f32,
    pub step: f32,
    pub y: Vec<f32>,
}
impl Height {
    pub(super) fn load(p: &Path) -> Result<Self> {
        let b = files::read(p)?;
        let f = |i: usize| f32::from_le_bytes(b[i..i + 4].try_into().unwrap());
        ensure!(b.len() > 16 && &b[..4] == b"SKHF", "{}: not a height map", p.display());
        let n = u32::from_le_bytes(b[4..8].try_into()?) as usize;
        ensure!(n > 1 && (b.len() - 16) / 4 / n >= n, "{}: the file is incomplete", p.display());
        Ok(Self { n, min: f(8), step: f(12), y: (0..n * n).map(|i| f(16 + i * 4)).collect() })
    }
    pub fn covers(&self, x: f32, z: f32) -> bool {
        let hi = self.min + self.step * (self.n - 1) as f32;
        (self.min..=hi).contains(&x) && (self.min..=hi).contains(&z)
    }
    pub fn at(&self, x: f32, z: f32) -> f32 {
        let m = (self.n - 1) as f32 - 0.001;
        let (u, v) = (((x - self.min) / self.step).clamp(0.0, m), ((z - self.min) / self.step).clamp(0.0, m));
        let (i, j) = (u as usize, v as usize);
        let (a, b) = (u - i as f32, v - j as f32);
        let g = |i: usize, j: usize| self.y[i * self.n + j];
        (g(i, j) * (1.0 - a) + g(i + 1, j) * a) * (1.0 - b) + (g(i, j + 1) * (1.0 - a) + g(i + 1, j + 1) * a) * b
    }
    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        let e = self.step;
        Vec3::new(self.at(x - e, z) - self.at(x + e, z), 2.0 * e, self.at(x, z - e) - self.at(x, z + e)).normalize()
    }
}

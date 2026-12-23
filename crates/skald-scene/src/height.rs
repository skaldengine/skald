//! Höhenkarte des Geländes: laden und an jeder Stelle Höhe und Neigung abfragen. Mehrere Karten liegen als Kacheln
//! nebeneinander, siehe `[[zone]]`.
use anyhow::{Result, ensure};
use glam::{Vec2, Vec3};
use skald_files as files;
use std::{path::Path, sync::Arc};

/// So weit unten liegt der Boden, den es nicht gibt
const VOID: f32 = 1e5;

/// Boden für Physik und Platzierung. Wo sich Kacheln überdecken, gilt die spätere.
#[derive(Clone, Default)]
pub struct Height {
    tiles: Vec<Arc<Tile>>,
}
/// Eine Karte, `n` × `n` Werte im Abstand `step` ab der Ecke (`x`, `z`)
pub struct Tile {
    n: usize,
    x: f32,
    z: f32,
    step: f32,
    lift: f32,
    y: Arc<Vec<f32>>,
}
impl Height {
    pub fn bytes(&self) -> u64 {
        self.tiles.iter().map(|t| size_of_val(&t.y[..]) as u64).sum()
    }
    /// Quadrat ab der Ecke (`min`, `min`), zeilenweise entlang z
    pub fn new(n: usize, min: f32, step: f32, y: Vec<f32>) -> Self {
        Self { tiles: vec![Arc::new(Tile { n, x: min, z: min, step, lift: 0.0, y: Arc::new(y) })] }
    }
    /// Eben auf Höhe 0: `height = ""`
    pub fn flat() -> &'static Self {
        static FLAT: Height = Height { tiles: Vec::new() };
        &FLAT
    }
    /// Gar kein Boden: `height = "none"`. Was fällt, fällt.
    pub fn none() -> Self {
        Self::new(2, -1.0, 2.0, vec![-VOID; 4])
    }
    /// Trägt an keiner Stelle
    pub fn is_none(&self) -> bool {
        !self.tiles.is_empty() && self.tiles.iter().all(|t| t.n == 2 && t.y[0] == -VOID)
    }
    pub fn load(p: &Path) -> Result<Self> {
        let b = files::read(p)?;
        let f = |i: usize| f32::from_le_bytes(b[i..i + 4].try_into().unwrap());
        ensure!(b.len() > 16 && &b[..4] == b"SKHF", "{}: not a height map", p.display());
        let n = u32::from_le_bytes(b[4..8].try_into()?) as usize;
        ensure!(n > 1 && (b.len() - 16) / 4 / n >= n, "{}: the file is incomplete", p.display());
        Ok(Self::new(n, f(8), f(12), (0..n * n).map(|i| f(16 + i * 4)).collect()))
    }
    /// Das Gegenstück zum Laden
    pub fn save(p: &Path, n: usize, corner: f32, step: f32, y: &[f32]) -> Result<()> {
        ensure!(y.len() == n * n, "a height map is a square");
        let mut b = b"SKHF".to_vec();
        b.extend((n as u32).to_le_bytes());
        [corner, step].iter().chain(y).for_each(|v| b.extend(v.to_le_bytes()));
        let tmp = p.with_extension("tmp");
        std::fs::write(&tmp, b)?;
        Ok(std::fs::rename(tmp, p)?)
    }
    /// Dieselben Kacheln an einem anderen Ort
    pub fn moved(&self, by: Vec3) -> Self {
        let tile = |t: &Arc<Tile>| Tile { x: t.x + by.x, z: t.z + by.z, lift: t.lift + by.y, y: t.y.clone(), ..**t };
        Self { tiles: self.tiles.iter().map(|t| Arc::new(tile(t))).collect() }
    }
    /// Beide zusammen, die Kacheln von `other` liegen oben
    pub fn with(&self, other: &Self) -> Self {
        Self { tiles: self.tiles.iter().chain(&other.tiles).cloned().collect() }
    }
    /// Ohne die Kacheln von `other`
    pub fn without(&self, other: &Self) -> Self {
        let kept = self.tiles.iter().filter(|t| !other.tiles.iter().any(|o| Arc::ptr_eq(t, o)));
        Self { tiles: kept.cloned().collect() }
    }
    /// Ecke, Kante in Metern und Zahl der Werte je Kante der ersten Kachel
    pub fn area(&self) -> (Vec2, f32, usize) {
        let t = self.tiles.first();
        t.map_or((Vec2::ZERO, 1.0, 2), |t| (Vec2::new(t.x, t.z), t.step * (t.n - 1) as f32, t.n))
    }
    #[inline]
    pub fn covers(&self, x: f32, z: f32) -> bool {
        self.tiles.iter().any(|t| t.covers(x, z))
    }
    /// Außerhalb aller Kacheln gilt der Rand der ersten.
    #[inline]
    pub fn at(&self, x: f32, z: f32) -> f32 {
        let t = self.tiles.iter().rev().find(|t| t.covers(x, z)).or(self.tiles.first());
        t.map_or(0.0, |t| t.at(x, z))
    }
    #[inline]
    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        let e = self.tiles.iter().rev().find(|t| t.covers(x, z)).or(self.tiles.first()).map_or(1.0, |t| t.step);
        Vec3::new(self.at(x - e, z) - self.at(x + e, z), 2.0 * e, self.at(x, z - e) - self.at(x, z + e)).normalize()
    }
}
impl Tile {
    #[inline]
    fn covers(&self, x: f32, z: f32) -> bool {
        let w = self.step * (self.n - 1) as f32;
        (self.x..=self.x + w).contains(&x) && (self.z..=self.z + w).contains(&z)
    }
    #[inline]
    fn at(&self, x: f32, z: f32) -> f32 {
        let m = (self.n - 1) as f32 - 0.001;
        let (u, v) = (((x - self.x) / self.step).clamp(0.0, m), ((z - self.z) / self.step).clamp(0.0, m));
        let (i, j) = (u as usize, v as usize);
        let (a, b) = (u - i as f32, v - j as f32);
        let g = |i: usize, j: usize| self.y[i * self.n + j];
        let y =
            (g(i, j) * (1.0 - a) + g(i + 1, j) * a) * (1.0 - b) + (g(i, j + 1) * (1.0 - a) + g(i + 1, j + 1) * a) * b;
        y + self.lift
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flat_carries_and_none_does_not() {
        assert_eq!((Height::flat().at(80.0, -3.0), Height::flat().normal(1.0, 2.0)), (0.0, Vec3::Y));
        assert!(!Height::flat().is_none() && Height::none().is_none());
    }
    #[test]
    fn tiles_lie_side_by_side() {
        let a = Height::new(3, -1.0, 1.0, vec![1.0; 9]);
        let b = Height::new(3, -1.0, 1.0, (0..9).map(|k| (k / 3) as f32).collect()).moved(Vec3::new(2.0, 5.0, 0.0));
        let both = a.with(&b);
        assert_eq!((both.at(0.0, 0.0), both.at(2.0, 0.0), both.at(2.5, 0.5)), (1.0, 6.0, 6.5));
        assert!(both.covers(3.0, 0.0) && !both.covers(3.1, 0.0));
        assert_eq!(both.at(50.0, 0.0), 1.0);
        assert_eq!(both.without(&b).at(2.0, 0.0), 1.0);
    }
}

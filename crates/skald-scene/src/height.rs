//! Höhenkarte des Geländes: laden und an jeder Stelle Höhe und Neigung abfragen. Mehrere Karten liegen als Kacheln
//! nebeneinander, siehe `[[zone]]`.
mod dug;

pub use dug::Changed;

use anyhow::{Result, ensure};
use glam::{Vec2, Vec3};
use skald_files as files;
use skald_land::Dug;
use std::{any::Any, path::Path, sync::Arc};

/// So weit unten liegt der Boden, den es nicht gibt
const VOID: f32 = 1e5;

/// Ein Boden, der sich ausrechnen lässt, statt als Karte dazuliegen: eine Landschaft. Orte zählen ab ihrer Mitte
pub trait Soil: Any + Send + Sync {
    fn at(&self, p: Vec2) -> f32;
    fn normal(&self, p: Vec2) -> Vec3;
    /// Wie `at`, auf einen Meter genau und dafür überall schnell
    fn wide(&self, p: Vec2) -> f32;
    /// Ist hier Luft, obwohl der Boden höher liegt?
    fn gap(&self, p: Vec3) -> bool;
    /// Hat der Boden hier ein Loch?
    fn open(&self, p: Vec2) -> bool;
    /// Kante in Metern und Zahl der Werte je Kante, wenn jemand eine Karte daraus macht
    fn size(&self) -> (f32, usize);
}
/// Boden für Physik und Platzierung. Wo sich Kacheln überdecken, gilt die spätere, wo keine liegt, das Land.
#[derive(Clone, Default)]
pub struct Height {
    tiles: Vec<Arc<Tile>>,
    /// Landschaft und wohin ihr Nullpunkt verschoben ist
    land: Option<(Arc<dyn Soil>, Vec3)>,
    /// Was im Land gegraben wurde
    dug: Option<Arc<Dug>>,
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
        Self { tiles: vec![Arc::new(Tile { n, x: min, z: min, step, lift: 0.0, y: Arc::new(y) })], ..Self::default() }
    }
    pub fn of_land(c: Arc<dyn Soil>) -> Self {
        Self { land: Some((c, Vec3::ZERO)), ..Self::default() }
    }
    /// Das Land unter allem, wenn es eines dieser Art gibt
    pub fn soil<T: Soil>(&self) -> Option<Arc<T>> {
        let l: Arc<dyn Any + Send + Sync> = self.land.as_ref()?.0.clone();
        l.downcast().ok()
    }
    /// Liegt unter allem ein Land?
    pub fn is_land(&self) -> bool {
        self.land.is_some()
    }
    /// Eben auf Höhe 0: `height = ""`
    pub fn flat() -> &'static Self {
        static FLAT: Height = Height { tiles: Vec::new(), land: None, dug: None };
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
        let land = self.land.as_ref().map(|(c, at)| (c.clone(), *at + by));
        Self { tiles: self.tiles.iter().map(|t| Arc::new(tile(t))).collect(), land, dug: self.dug.clone() }
    }
    /// Beide zusammen, die Kacheln von `other` liegen oben
    pub fn with(&self, other: &Self) -> Self {
        Self {
            tiles: self.tiles.iter().chain(&other.tiles).cloned().collect(),
            land: self.land.clone().or(other.land.clone()),
            dug: if self.is_land() { self.dug.clone() } else { other.dug.clone() },
        }
    }
    /// Ohne die Kacheln von `other`
    pub fn without(&self, other: &Self) -> Self {
        let kept = self.tiles.iter().filter(|t| !other.tiles.iter().any(|o| Arc::ptr_eq(t, o)));
        Self { tiles: kept.cloned().collect(), land: self.land.clone(), dug: self.dug.clone() }
    }
    /// Rechtecke, in denen der Boden von `other` anders liegt, `None` = womöglich überall
    pub fn changes(&self, other: &Self) -> Option<Vec<(Vec2, Vec2)>> {
        let land = match (&self.land, &other.land) {
            (Some(a), Some(b)) => Arc::ptr_eq(&a.0, &b.0) && a.1 == b.1,
            (a, b) => a.is_none() && b.is_none(),
        };
        // Ohne Land zählt außerhalb aller Kacheln der Rand der ersten
        let rim = match (self.tiles.first(), other.tiles.first()) {
            _ if self.land.is_some() => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        let new = |a: &Self, b: &Self| -> Vec<(Vec2, Vec2)> {
            let own = a.tiles.iter().filter(|t| !b.tiles.iter().any(|o| Arc::ptr_eq(t, o)));
            own.map(|t| t.area()).collect()
        };
        (land && rim).then(|| [new(self, other), new(other, self), self.redug(other)].concat())
    }
    /// Ecke, Kante in Metern und Zahl der Werte je Kante der ersten Kachel
    pub fn area(&self) -> (Vec2, f32, usize) {
        if let (None, Some((c, at))) = (self.tiles.first(), &self.land) {
            let (size, n) = c.size();
            return (Vec2::new(at.x, at.z) - size * 0.5, size, n);
        }
        let t = self.tiles.first();
        t.map_or((Vec2::ZERO, 1.0, 2), |t| (Vec2::new(t.x, t.z), t.step * (t.n - 1) as f32, t.n))
    }
    #[inline]
    pub fn covers(&self, x: f32, z: f32) -> bool {
        self.land.is_some() || self.tiles.iter().any(|t| t.covers(x, z))
    }
    /// Kachel oder Land, was hier gilt. Außerhalb aller Kacheln gilt der Rand der ersten.
    fn source(&self, x: f32, z: f32) -> Source<'_> {
        if let Some(t) = self.tiles.iter().rev().find(|t| t.covers(x, z)) {
            return Source::Tile(t);
        }
        match &self.land {
            Some((c, at)) => Source::Land(&**c, *at),
            None => self.tiles.first().map_or(Source::Nothing, |t| Source::Tile(t)),
        }
    }
    #[inline]
    pub fn at(&self, x: f32, z: f32) -> f32 {
        match self.source(x, z) {
            Source::Tile(t) => t.at(x, z),
            Source::Land(c, o) => {
                let p = Vec2::new(x - o.x, z - o.z);
                c.at(p) + self.up(p) + o.y
            }
            Source::Nothing => 0.0,
        }
    }
    /// Wie `at`, bei einem Land nur auf einen Meter genau und dafür auch aus der Ferne schnell
    pub fn wide(&self, x: f32, z: f32) -> f32 {
        match self.source(x, z) {
            Source::Land(c, o) => {
                let p = Vec2::new(x - o.x, z - o.z);
                c.wide(p) + self.up(p) + o.y
            }
            _ => self.at(x, z),
        }
    }
    /// Wie `wide`, aber hinter dem Rand aller Karten geht es ins Bodenlose: Dort liegt offenes Meer
    pub fn under_sea(&self, x: f32, z: f32) -> f32 {
        if self.tiles.is_empty() || self.covers(x, z) { self.wide(x, z) } else { -VOID }
    }
    #[inline]
    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        let e = match self.source(x, z) {
            Source::Tile(t) => t.step,
            Source::Land(c, o) => {
                let p = Vec2::new(x - o.x, z - o.z);
                return self.tilt(p, c.normal(p));
            }
            Source::Nothing => 1.0,
        };
        Vec3::new(self.at(x - e, z) - self.at(x + e, z), 2.0 * e, self.at(x, z - e) - self.at(x, z + e)).normalize()
    }
    /// Ist hier Luft, obwohl der Boden höher liegt? Nur Länder haben Höhlen
    pub fn gap(&self, p: Vec3) -> bool {
        matches!(self.source(p.x, p.z), Source::Land(c, o) if c.gap(p - o))
    }
    /// Hat der Boden hier ein Loch?
    pub fn open(&self, x: f32, z: f32) -> bool {
        matches!(self.source(x, z), Source::Land(c, o) if c.open(Vec2::new(x - o.x, z - o.z)))
    }
}
enum Source<'a> {
    Tile(&'a Tile),
    Land(&'a dyn Soil, Vec3),
    Nothing,
}
impl Tile {
    fn area(&self) -> (Vec2, Vec2) {
        let lo = Vec2::new(self.x, self.z);
        (lo, lo + self.step * (self.n - 1) as f32)
    }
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
        // Was dazukam, ändert nur seinen Platz. Fehlt die erste, ändert sich auch alles außerhalb
        let place = vec![(Vec2::new(1.0, -1.0), Vec2::new(3.0, 1.0))];
        assert_eq!((a.changes(&both), both.changes(&a)), (Some(place.clone()), Some(place)));
        assert_eq!((both.changes(&b), a.changes(&a)), (None, Some(vec![])));
    }
}

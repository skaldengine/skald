//! Ein Raster von Werten über dem Land und alles, was man damit rechnet: lesen mit weichen Übergängen, glätten,
//! vergrößern, Abstände.
mod distance;
mod flood;
mod heap;
mod light;

pub use distance::distance;
pub(crate) use flood::AROUND;
pub use flood::{NOWHERE, flood};
pub use light::open_sky;

use glam::Vec2;
use rayon::prelude::*;

/// `n` × `n` Punkte im Abstand `step` ab der Ecke (`lo`, `lo`), zeilenweise entlang x
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub n: usize,
    pub lo: f32,
    pub step: f32,
    pub v: Vec<f32>,
}
impl Field {
    pub fn new(n: usize, lo: f32, step: f32) -> Self {
        Self { n, lo, step, v: vec![0.0; n * n] }
    }
    /// Quadrat um den Nullpunkt mit dieser Kante
    pub fn around(size: f32, step: f32) -> Self {
        let n = (size / step).round() as usize + 1;
        Self::new(n, -size * 0.5, size / (n - 1) as f32)
    }
    pub fn like(&self, v: Vec<f32>) -> Self {
        Self { v, ..*self }
    }
    pub fn place(&self, i: usize, j: usize) -> Vec2 {
        Vec2::new(self.lo + i as f32 * self.step, self.lo + j as f32 * self.step)
    }
    pub fn hi(&self) -> f32 {
        self.lo + (self.n - 1) as f32 * self.step
    }
    /// Jeden Punkt neu berechnen
    pub fn fill(&mut self, f: impl Fn(Vec2, f32) -> f32 + Sync) {
        let (n, lo, step) = (self.n, self.lo, self.step);
        self.v.par_chunks_mut(n).enumerate().for_each(|(j, row)| {
            for (i, v) in row.iter_mut().enumerate() {
                *v = f(Vec2::new(lo + i as f32 * step, lo + j as f32 * step), *v);
            }
        });
    }
    #[inline]
    pub fn at(&self, i: isize, j: isize) -> f32 {
        let m = self.n as isize - 1;
        self.v[j.clamp(0, m) as usize * self.n + i.clamp(0, m) as usize]
    }
    /// Nächster Punkt des Rasters
    pub fn cell(&self, p: Vec2) -> (usize, usize) {
        let u = ((p - self.lo) / self.step).round().clamp(Vec2::ZERO, Vec2::splat((self.n - 1) as f32));
        (u.x as usize, u.y as usize)
    }
    #[inline]
    pub fn covers(&self, p: Vec2) -> bool {
        p.min_element() >= self.lo && p.max_element() <= self.hi()
    }
    /// Gerade zwischen vier Punkten
    #[inline]
    pub fn linear(&self, p: Vec2) -> f32 {
        let (i, j, t) = self.part(p);
        let r = |j: isize| {
            let (a, b) = (self.at(i, j), self.at(i + 1, j));
            a + (b - a) * t.x
        };
        let (a, b) = (r(j), r(j + 1));
        a + (b - a) * t.y
    }
    /// Glatte Fläche durch alle Punkte (Catmull-Rom): Nahe an der Kamera sieht niemand das grobe Raster
    #[inline]
    pub fn cubic(&self, p: Vec2) -> f32 {
        let (i, j, t) = self.part(p);
        let w = |t: f32| {
            let (t2, t3) = (t * t, t * t * t);
            [-0.5 * t3 + t2 - 0.5 * t, 1.5 * t3 - 2.5 * t2 + 1.0, -1.5 * t3 + 2.0 * t2 + 0.5 * t, 0.5 * t3 - 0.5 * t2]
        };
        let (u, v) = (w(t.x), w(t.y));
        let m = self.n as isize;
        if i > 0 && j > 0 && i + 2 < m && j + 2 < m {
            let base = (j - 1) as usize * self.n + (i - 1) as usize;
            return (0..4)
                .map(|b| {
                    let r = &self.v[base + b * self.n..][..4];
                    (r[0] * u[0] + r[1] * u[1] + r[2] * u[2] + r[3] * u[3]) * v[b]
                })
                .sum();
        }
        (0..4).map(|b| (0..4).map(|a| self.at(i + a - 1, j + b - 1) * u[a as usize]).sum::<f32>() * v[b as usize]).sum()
    }
    #[inline]
    fn part(&self, p: Vec2) -> (isize, isize, Vec2) {
        let u = ((p - self.lo) / self.step).clamp(Vec2::ZERO, Vec2::splat((self.n - 1) as f32));
        let c = u.floor().min(Vec2::splat((self.n - 2) as f32));
        (c.x as isize, c.y as isize, u - c)
    }
    /// Steigung der Fläche in x und z, über einen Punkt nach jeder Seite
    pub fn slope(&self, p: Vec2) -> Vec2 {
        self.fall(p, self.step)
    }
    /// Dasselbe über `e` Meter nach jeder Seite
    pub fn fall(&self, p: Vec2, e: f32) -> Vec2 {
        Vec2::new(
            self.linear(p + Vec2::X * e) - self.linear(p - Vec2::X * e),
            self.linear(p + Vec2::Y * e) - self.linear(p - Vec2::Y * e),
        ) / (2.0 * e)
    }
    /// Dasselbe Gebiet mit anderem Abstand der Punkte
    pub fn resized(&self, n: usize) -> Self {
        let mut out = Self::new(n, self.lo, (self.n - 1) as f32 * self.step / (n - 1) as f32);
        // Beim Verkleinern erst mitteln, sonst fallen Grate durch die Maschen
        let r = ((self.n - 1) / (n - 1)).saturating_sub(1).div_ceil(2);
        let soft = if r > 0 { Some(self.blurred(r, 1)) } else { None };
        let src = soft.as_ref().unwrap_or(self);
        out.fill(|p, _| src.cubic(p));
        out
    }
    /// Kasten mit Radius `r`, `times`-mal: dreimal ist fast eine Glocke
    pub fn blurred(&self, r: usize, times: usize) -> Self {
        let n = self.n;
        let mut v = self.v.clone();
        let mut t = vec![0.0; n * n];
        for _ in 0..times {
            // Waagrecht, dann gedreht noch einmal waagrecht
            for _ in 0..2 {
                v.par_chunks(n).zip(t.par_chunks_mut(n)).for_each(|(a, b)| line(a, b, r));
                transpose(&t, &mut v, n);
            }
        }
        self.like(v)
    }
    pub fn range(&self) -> (f32, f32) {
        self.v
            .par_iter()
            .fold(|| (f32::MAX, f32::MIN), |a, v| (a.0.min(*v), a.1.max(*v)))
            .reduce(|| (f32::MAX, f32::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)))
    }
}
fn line(a: &[f32], b: &mut [f32], r: usize) {
    let n = a.len() as isize;
    let at = |i: isize| a[i.clamp(0, n - 1) as usize] as f64;
    let r = r as isize;
    let mut sum: f64 = (-r..=r).map(at).sum();
    let k = 1.0 / (2 * r + 1) as f64;
    for i in 0..n {
        b[i as usize] = (sum * k) as f32;
        sum += at(i + r + 1) - at(i - r);
    }
}
/// In Kacheln, damit der Zwischenspeicher reicht
fn transpose(a: &[f32], b: &mut [f32], n: usize) {
    b.par_chunks_mut(n * 32).enumerate().for_each(|(k, rows)| {
        let from = k * 32;
        for i0 in (0..n).step_by(32) {
            for (j, row) in rows.chunks_mut(n).enumerate() {
                for i in i0..(i0 + 32).min(n) {
                    row[i] = a[i * n + from + j];
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reading_goes_through_the_points() {
        let mut f = Field::around(20.0, 1.0);
        assert_eq!((f.n, f.lo, f.hi()), (21, -10.0, 10.0));
        f.fill(|p, _| p.x * 2.0 - p.y);
        for p in [Vec2::new(0.3, 2.7), Vec2::new(-9.9, 9.9), Vec2::new(10.0, -10.0)] {
            assert!((f.linear(p) - (p.x * 2.0 - p.y)).abs() < 1e-4);
        }
        assert!((f.cubic(Vec2::new(3.4, -2.2)) - 9.0).abs() < 1e-4);
        assert!((f.slope(Vec2::new(1.5, 1.5)) - Vec2::new(2.0, -1.0)).length() < 1e-4);
        let g = f.resized(41);
        assert!((g.cubic(Vec2::new(2.5, 2.5)) - 2.5).abs() < 1e-3 && g.step == 0.5);
    }
    #[test]
    fn blurring_keeps_the_sum_and_direction() {
        let mut f = Field::new(33, 0.0, 1.0);
        f.v[16 * 33 + 10] = 1.0;
        let g = f.blurred(2, 2);
        assert!((g.v.iter().sum::<f32>() - 1.0).abs() < 1e-4);
        let top = g.v.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0;
        assert_eq!(top, 16 * 33 + 10);
    }
}

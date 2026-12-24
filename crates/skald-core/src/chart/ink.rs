//! Aus dem, was an jedem Punkt ist, wird Farbe: Schatten an den Hängen, Höhenlinien, Ufer, Grundrisse.
use super::{ChartDesc, Color, Ground, Raster};
use rayon::prelude::*;

/// Feine Linien, jede fünfte ist kräftig
const STRONG: i32 = 5;

pub(super) struct Ink<'a> {
    d: &'a ChartDesc,
    r: &'a Raster,
    g: &'a Ground,
    low: f32,
    range: f32,
    /// Meter zwischen zwei Höhenlinien, `None` = das Land ist zu flach
    step: Option<f32>,
}
fn mix(a: [f32; 3], b: Color, k: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * (k * b[3]).clamp(0.0, 1.0))
}
/// Papier ist nie ganz gleichmäßig. Immer dieselben Körner an derselben Stelle
fn grain(i: usize) -> f32 {
    let h = (i as u32).wrapping_mul(0x9e37_79b9);
    let h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    ((h >> 16) & 0xff) as f32 / 255.0 - 0.5
}
/// Etwa zehn Linien über die ganze Höhe, in runden Schritten
fn step(range: f32) -> Option<f32> {
    let want = range / 10.0;
    [0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0].into_iter().find(|s| *s >= want).filter(|_| range > 1.5)
}

impl<'a> Ink<'a> {
    pub fn new(d: &'a ChartDesc, r: &'a Raster, g: &'a Ground) -> Self {
        let bounds = |a: (f32, f32), h: &f32| (a.0.min(*h), a.1.max(*h));
        let (low, high) = g.height.iter().fold((f32::MAX, f32::MIN), bounds);
        let range = high - low;
        let step = if d.contour == 0.0 { step(range) } else { Some(d.contour).filter(|c| *c > 0.0) };
        Self { d, r, g, low, range, step }
    }
    pub fn paint(&self) -> Vec<u8> {
        let one = |i: usize| {
            // Ein durchsichtiger Rand, damit außerhalb des Bildes nichts verschmiert
            let (x, y) = (i % self.r.wide, i / self.r.wide);
            let edge = x == 0 || y == 0 || x + 1 == self.r.wide || y + 1 == self.r.high;
            let c = self.at(i);
            let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
            [byte(c[0]), byte(c[1]), byte(c[2]), if edge { 0 } else { 255 }]
        };
        (0..self.r.len()).into_par_iter().with_min_len(256).flat_map_iter(one).collect()
    }
    fn at(&self, i: usize) -> [f32; 3] {
        let (d, g) = (self.d, self.g);
        let near = |dx, dy| self.r.beside(i, dx, dy);
        if g.wall[i] {
            let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(x, y)| !g.wall[near(*x, *y)]);
            let k = if edge { 0.62 } else { 1.0 };
            return [0, 1, 2].map(|c| d.wall[c] * k + grain(i) * 0.012);
        }
        let h = g.height[i];
        let t = (h - self.low) / self.range.max(1.0);
        let slope = |a: usize, b: usize| (g.height[b] - g.height[a]) / (2.0 * self.r.cell);
        // Licht von links oben, wie auf jeder Karte
        let light = slope(near(-1, 0), near(1, 0)) + slope(near(0, -1), near(0, 1));
        let light = 1.0 + (light * 0.55).clamp(-0.42, 0.30);
        let mut c = mix([d.land[0], d.land[1], d.land[2]], d.high, t);
        if g.road[i] {
            c = mix(c, d.road, 0.8);
        }
        if let Some(a) = self.contour(i, h).filter(|_| self.depth(i) <= 0.0) {
            c = mix(c, d.line, a);
        }
        c = c.map(|v| v * light);
        if self.depth(i) > 0.03 {
            let deep = 1.0 - (self.depth(i) / 5.0).min(1.0) * 0.38;
            let shore = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(x, y)| self.depth(near(*x, *y)) <= 0.03);
            c = [0, 1, 2].map(|k| d.water[k] * if shore { 0.55 } else { deep });
        } else if self.under_wall(i) {
            // Wände werfen einen kurzen Schatten, dadurch heben sie sich ab
            c = c.map(|v| v * 0.80);
        }
        c.map(|v| v * (1.0 + grain(i) * 0.05))
    }
    fn depth(&self, i: usize) -> f32 {
        self.g.depth.get(i).copied().unwrap_or(0.0)
    }
    fn under_wall(&self, i: usize) -> bool {
        self.g.wall[self.r.beside(i, -1, -1)] || self.g.wall[self.r.beside(i, -2, -2)]
    }
    /// Wie kräftig hier eine Höhenlinie ist
    fn contour(&self, i: usize, h: f32) -> Option<f32> {
        let s = self.step?;
        let of = |h: f32| (h / s).floor() as i32;
        let n = of(h);
        let o = [(1, 0), (0, 1)].map(|(x, y)| of(self.g.height[self.r.beside(i, x, y)]));
        let line = o.into_iter().find(|o| *o != n)?.max(n);
        Some(if line % STRONG == 0 { 1.0 } else { 0.55 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lines_come_in_round_steps() {
        assert_eq!((step(1.0), step(8.0), step(37.0), step(400.0)), (None, Some(1.0), Some(5.0), Some(50.0)));
    }
    #[test]
    fn a_wall_is_darker_than_the_ground_and_the_rim_is_clear() {
        let d = ChartDesc { from: [0.0; 2], to: [32.0; 2], size: 32, ..Default::default() };
        let r = Raster::new(&d).unwrap();
        let mut wall = vec![false; r.len()];
        wall[16 * 32 + 16] = true;
        let g = Ground { height: vec![0.0; r.len()], depth: vec![], road: vec![false; r.len()], wall };
        let px = Ink::new(&d, &r, &g).paint();
        let at = |x: usize, y: usize| &px[(y * 32 + x) * 4..][..4];
        assert!(at(16, 16)[0] < at(8, 8)[0] / 2);
        assert_eq!((at(0, 5)[3], at(5, 5)[3]), (0, 255));
    }
}

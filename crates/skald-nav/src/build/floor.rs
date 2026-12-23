//! Begehbare Zellen: wo man stehen kann, wie sie zusammenhängen und wie weit es zur nächsten Wand oder Kante ist.
use super::{Frame, Site, voxel::Columns};
use crate::{Body, DEEP, GROUND, WATER};

pub(super) const NO: u32 = u32::MAX;
/// Nachbarn: −x, +z, +x, −z
pub(super) const WAYS: [(i32, i32); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

#[derive(Clone, Copy, Debug)]
pub(super) struct Cell {
    pub y: f32,
    /// Höhe der Decke
    pub top: f32,
    pub next: [u32; 4],
    /// 0 = nicht begehbar
    pub area: u8,
    pub region: u16,
}
pub(super) struct Floor {
    pub w: usize,
    pub start: Vec<u32>,
    pub cells: Vec<Cell>,
}
impl Floor {
    pub fn new(c: &Columns, b: &Body, f: &Frame) -> Self {
        let steep = b.slope.to_radians().cos();
        let mut out = Self { w: f.w, start: vec![0], cells: vec![] };
        for k in 0..f.w * f.w {
            let s = c.at(k);
            let mut below: Option<f32> = None;
            for (i, a) in s.iter().enumerate() {
                let top = s.get(i + 1).map_or(f32::MAX, |n| n.lo);
                let mut good = a.flat >= steep;
                // Ein Buckel, den man vom Boden daneben aus übersteigt, trägt auch, wenn er schräg ist
                good |= below.is_some_and(|y| a.hi - y <= b.step);
                below = (a.flat >= steep).then_some(a.hi);
                if good && top - a.hi >= b.height {
                    out.cells.push(Cell { y: a.hi, top, next: [NO; 4], area: GROUND, region: 0 });
                }
            }
            out.start.push(out.cells.len() as u32);
        }
        out.connect(b);
        out
    }
    pub fn column(&self, k: usize) -> std::ops::Range<usize> {
        self.start[k] as usize..self.start[k + 1] as usize
    }
    fn connect(&mut self, b: &Body) {
        let w = self.w as i32;
        for z in 0..w {
            for x in 0..w {
                for i in self.column((z * w + x) as usize) {
                    let c = self.cells[i];
                    for (d, (dx, dz)) in WAYS.iter().enumerate() {
                        let (u, v) = (x + dx, z + dz);
                        if u < 0 || v < 0 || u >= w || v >= w {
                            continue;
                        }
                        let fits = |n: &Cell| {
                            (n.y - c.y).abs() <= b.step && n.top.min(c.top) - n.y.max(c.y) >= b.height * 0.92
                        };
                        let near = self.column((v * w + u) as usize).filter(|n| fits(&self.cells[*n]));
                        let best = near.min_by(|p, q| {
                            let d = |n: &usize| (self.cells[*n].y - c.y).abs();
                            d(p).total_cmp(&d(q))
                        });
                        self.cells[i].next[d] = best.map_or(NO, |n| n as u32);
                    }
                }
            }
        }
    }
    /// Zellen entfernen, deren Mitte näher als `r` Zellen an einer Wand oder Kante liegt
    pub fn shrink(&mut self, r: f32) {
        // Abstand in halben Zellen, schräg 1,5 davon
        let edge = |c: &Cell| c.next.contains(&NO);
        let mut d: Vec<u16> = self.cells.iter().map(|c| if edge(c) { 1 } else { 9999 }).collect();
        let all = self.cells.len();
        for i in 0..all {
            let c = &self.cells[i];
            // Von −x und −z her
            for (a, b) in [(0, 3), (3, 2)] {
                if let Some(n) = pick(c, a) {
                    d[i] = d[i].min(d[n] + 2);
                    if let Some(m) = pick(&self.cells[n], b) {
                        d[i] = d[i].min(d[m] + 3);
                    }
                }
            }
        }
        for i in (0..all).rev() {
            let c = &self.cells[i];
            for (a, b) in [(2, 1), (1, 0)] {
                if let Some(n) = pick(c, a) {
                    d[i] = d[i].min(d[n] + 2);
                    if let Some(m) = pick(&self.cells[n], b) {
                        d[i] = d[i].min(d[m] + 3);
                    }
                }
            }
        }
        for (c, d) in self.cells.iter_mut().zip(d) {
            if (d as f32) * 0.5 < r {
                c.area = 0;
            }
        }
    }
    /// Flächenarten: Wasser und die Bereiche der Szene
    pub fn paint(&mut self, site: &Site, b: &Body, f: &Frame) {
        for k in 0..self.w * self.w {
            let r = self.column(k);
            if r.is_empty() {
                continue;
            }
            let mut p = f.center(k % self.w, k / self.w);
            let level = (site.water)(p.x, p.z);
            for c in &mut self.cells[r] {
                if c.area == 0 {
                    continue;
                }
                if let Some(d) = level.map(|y| y - c.y).filter(|d| *d > 0.12) {
                    c.area = if d > b.wade { DEEP } else { WATER };
                }
                p.y = c.y + 0.1;
                if let Some(m) = site.marks.iter().rev().find(|m| m.holds(p)) {
                    c.area = m.area;
                }
            }
        }
    }
}
fn pick(c: &Cell, way: usize) -> Option<usize> {
    (c.next[way] != NO).then_some(c.next[way] as usize)
}

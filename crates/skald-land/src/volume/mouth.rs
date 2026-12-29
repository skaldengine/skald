use super::{RIM, Volume};
use glam::{Vec2, Vec3Swizzles};
use rayon::prelude::*;
use std::collections::BTreeSet;

pub(super) const INNER: f32 = 2.8;
pub(super) const OUTER: f32 = 4.4;
pub(super) const STEP: f32 = 0.35;
const KNOWN: f32 = 24.0;
const WHOLE: f32 = 500.0 * STEP;
const PART: f32 = 365.0 * STEP;

#[derive(Clone, Debug, Default)]
pub(super) struct Mouth(Vec<Window>);
impl Mouth {
    pub fn new(v: &Volume, open: impl Fn(Vec2) -> bool + Sync) -> Self {
        let (lo, hi) = (v.lo.xz(), v.hi.xz());
        if (hi - lo).max_element() <= WHOLE {
            return Self(Window::new(lo, hi, KNOWN, open).into_iter().collect());
        }
        let near = 8.0;
        let mut parts = BTreeSet::new();
        for (p, r) in v.spine(near) {
            let r = Vec2::splat(r + v.reach() + near);
            let [a, b] = [p.xz() - r, p.xz() + r].map(|p| ((p - lo).max(Vec2::ZERO) / PART).floor().as_ivec2());
            parts.extend((a.y..=b.y).flat_map(|z| (a.x..=b.x).map(move |x| [x, z])));
        }
        let known = KNOWN.max(v.points[0][3] * 3.0);
        let window = |[x, z]: [i32; 2]| {
            let lo = lo + Vec2::new(x as f32, z as f32) * PART;
            Window::new(lo, lo + PART, known, &open)
        };
        Self(parts.into_iter().filter_map(window).collect())
    }
    pub fn away(&self, p: Vec2) -> f32 {
        self.0.iter().map(|w| w.away(p)).fold(f32::MAX, f32::min)
    }
    pub fn around(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.0.iter().flat_map(Window::around)
    }
}
impl Volume {
    fn reach(&self) -> f32 {
        self.desc.rough * self.points[0][3].max(0.1) + 2.0 * self.desc.soft + RIM
    }
    pub(super) fn over(&self, p: Vec2) -> bool {
        if p.cmplt(self.lo.xz()).any() || p.cmpgt(self.hi.xz()).any() {
            return false;
        }
        let more = self.reach();
        let near = |a: &[f32; 4], b: &[f32; 4]| {
            let (from, to) = (Vec2::new(a[0], a[2]), Vec2::new(b[0], b[2]));
            let way = to - from;
            let t = ((p - from).dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0);
            p.distance(from + way * t) < a[3].max(b[3]) + more
        };
        if self.lone() {
            self.points.iter().any(|a| near(a, a))
        } else {
            self.points.windows(2).any(|w| near(&w[0], &w[1]))
        }
    }
}

#[derive(Clone, Debug)]
struct Window {
    lo: Vec2,
    n: [usize; 2],
    away: Vec<f32>,
}
impl Window {
    fn new(lo: Vec2, hi: Vec2, known: f32, open: impl Fn(Vec2) -> bool + Sync) -> Option<Self> {
        let lo = lo - known - STEP;
        let n = ((hi + known + STEP - lo) / STEP).ceil().max(Vec2::ONE).as_uvec2() + 1;
        let (nx, nz) = (n.x as usize, n.y as usize);
        let at = |k: usize| lo + Vec2::new((k % nx) as f32, (k / nx) as f32) * STEP;
        let mut away: Vec<f32> =
            (0..nx * nz).into_par_iter().map(|k| if open(at(k)) { 0.0 } else { f32::MAX }).collect();
        if !away.contains(&0.0) {
            return None;
        }
        let slant = STEP * std::f32::consts::SQRT_2;
        let mut pass = |k: usize, turn: isize| {
            let (i, j) = ((k % nx) as isize, (k / nx) as isize);
            for (x, z, d) in [(-1, 0, STEP), (0, -1, STEP), (-1, -1, slant), (1, -1, slant)] {
                let (a, b) = (i + x * turn, j + z * turn);
                if a >= 0 && b >= 0 && a < nx as isize && b < nz as isize {
                    away[k] = away[k].min(away[b as usize * nx + a as usize] + d);
                }
            }
        };
        (0..nx * nz).for_each(|k| pass(k, 1));
        (0..nx * nz).rev().for_each(|k| pass(k, -1));
        Some(Self { lo, n: [nx, nz], away })
    }
    fn away(&self, p: Vec2) -> f32 {
        let q = (p - self.lo) / STEP;
        let [nx, nz] = self.n;
        if q.min_element() < 0.0 || q.x >= (nx - 1) as f32 || q.y >= (nz - 1) as f32 {
            return f32::MAX;
        }
        let (i, j) = (q.x as usize, q.y as usize);
        let t = q - q.floor();
        let v = |a: usize, b: usize| self.away[(j + b) * nx + i + a].min(1e6);
        let row = |b: usize| v(0, b) + (v(1, b) - v(0, b)) * t.x;
        row(0) + (row(1) - row(0)) * t.y
    }
    fn around(&self) -> impl Iterator<Item = Vec2> + '_ {
        let near = self.away.iter().enumerate().filter(|a| *a.1 < OUTER + STEP);
        near.map(|(k, _)| self.lo + Vec2::new((k % self.n[0]) as f32, (k / self.n[0]) as f32) * STEP)
    }
}

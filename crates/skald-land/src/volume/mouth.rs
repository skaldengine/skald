//! Wo eine Höhle den Boden öffnet, und wie weit es bis dahin ist. Um die Öffnung herum liegt ihr Netz statt der
//! Kachel, denn deren Felder sind an einer Wand hoch und schmal: Ein Loch darin hätte Zacken.
use glam::Vec2;
use rayon::prelude::*;

/// So weit um die Öffnung fehlt die Kachel
pub(super) const INNER: f32 = 2.8;
/// So weit reicht das Netz der Höhle auf dem Boden
pub(super) const OUTER: f32 = 4.4;
/// So weit weiß man, wie weit es bis zur Öffnung ist: Danach richten sich Geröll, Feuchte und Bewuchs
const KNOWN: f32 = 24.0;

#[derive(Clone, Debug, Default)]
pub(super) struct Mouth {
    lo: Vec2,
    step: f32,
    n: [usize; 2],
    /// Abstand zur Öffnung in Metern, waagrecht
    away: Vec<f32>,
}
impl Mouth {
    pub fn new(lo: Vec2, hi: Vec2, open: impl Fn(Vec2) -> bool + Sync) -> Self {
        let step = ((hi - lo).max_element() / 500.0).max(0.35);
        let lo = lo - KNOWN - step;
        let n = ((hi + KNOWN + step - lo) / step).ceil().max(Vec2::ONE).as_uvec2() + 1;
        let (nx, nz) = (n.x as usize, n.y as usize);
        let at = |k: usize| lo + Vec2::new((k % nx) as f32, (k / nx) as f32) * step;
        let mut away: Vec<f32> =
            (0..nx * nz).into_par_iter().map(|k| if open(at(k)) { 0.0 } else { f32::MAX }).collect();
        // Zwei Durchgänge, jeder kennt die vier Nachbarn, die schon fertig sind
        let slant = step * std::f32::consts::SQRT_2;
        let mut pass = |k: usize, turn: isize| {
            let (i, j) = ((k % nx) as isize, (k / nx) as isize);
            for (x, z, d) in [(-1, 0, step), (0, -1, step), (-1, -1, slant), (1, -1, slant)] {
                let (a, b) = (i + x * turn, j + z * turn);
                if a >= 0 && b >= 0 && a < nx as isize && b < nz as isize {
                    away[k] = away[k].min(away[b as usize * nx + a as usize] + d);
                }
            }
        };
        (0..nx * nz).for_each(|k| pass(k, 1));
        (0..nx * nz).rev().for_each(|k| pass(k, -1));
        Self { lo, step, n: [nx, nz], away }
    }
    pub fn away(&self, p: Vec2) -> f32 {
        let q = (p - self.lo) / self.step;
        let [nx, nz] = self.n;
        if nx == 0 || q.min_element() < 0.0 || q.x >= (nx - 1) as f32 || q.y >= (nz - 1) as f32 {
            return f32::MAX;
        }
        let (i, j) = (q.x as usize, q.y as usize);
        let t = q - q.floor();
        let v = |a: usize, b: usize| self.away[(j + b) * nx + i + a].min(1e6);
        let row = |b: usize| v(0, b) + (v(1, b) - v(0, b)) * t.x;
        row(0) + (row(1) - row(0)) * t.y
    }
    /// Stellen, über denen das Netz Boden braucht
    pub fn around(&self) -> impl Iterator<Item = Vec2> + '_ {
        let near = self.away.iter().enumerate().filter(|a| *a.1 < OUTER + self.step);
        near.map(|(k, _)| self.lo + Vec2::new((k % self.n[0]) as f32, (k / self.n[0]) as f32) * self.step)
    }
}

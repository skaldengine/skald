//! Glatte Linien durch ein paar Punkte, in gleich langen Schritten abgelegt: Der Ort zu einer Strecke ist ein Griff.
use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Ungefährer Abstand zweier Punkte
const STEP: f32 = 2.0;
const MOST: usize = 1 << 17;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Curve {
    pub pts: Vec<[f32; 2]>,
    /// Meter zwischen zwei Punkten
    pub step: f32,
}
impl Curve {
    /// Durch alle Punkte, ohne Schleifen auch bei ungleichen Abständen (Catmull-Rom, zentripetal)
    pub fn through(p: &[Vec2]) -> Self {
        let mut p = p.to_vec();
        p.dedup_by(|a, b| a.distance(*b) < 0.05);
        if p.len() < 3 {
            return Self::along(&p);
        }
        let n = p.len();
        let (first, last) = (p[0] * 2.0 - p[1], p[n - 1] * 2.0 - p[n - 2]);
        let at = |i: i32| {
            if i < 0 {
                first
            } else if i as usize >= n {
                last
            } else {
                p[i as usize]
            }
        };
        let mut line = vec![p[0]];
        for i in 0..n as i32 - 1 {
            let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            let k = |a: Vec2, b: Vec2| a.distance(b).sqrt().max(0.05);
            let (t1, t2, t3) = (k(a, b), k(a, b) + k(b, c), k(a, b) + k(b, c) + k(c, d));
            let m = ((b.distance(c) / 0.5).ceil() as usize).clamp(1, 400);
            for j in 1..=m {
                let t = t1 + (t2 - t1) * j as f32 / m as f32;
                let mix = |p: Vec2, q: Vec2, u: f32, v: f32| p + (q - p) * ((t - u) / (v - u));
                let (x, y, z) = (mix(a, b, 0.0, t1), mix(b, c, t1, t2), mix(c, d, t2, t3));
                line.push(mix(mix(x, y, 0.0, t2), mix(y, z, t1, t3), t1, t2));
            }
        }
        Self::along(&line)
    }
    /// Eine Linie in gleiche Schritte teilen
    pub fn along(line: &[Vec2]) -> Self {
        let line: &[Vec2] = if line.is_empty() { &[Vec2::ZERO] } else { line };
        let total: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
        let n = ((total / STEP).round() as usize).clamp(1, MOST);
        let step = (total / n as f32).max(1e-4);
        let mut pts = Vec::with_capacity(n + 1);
        let (mut done, mut k) = (0.0, 0);
        for i in 0..n {
            let want = i as f32 * step;
            while k + 2 < line.len() && done + line[k].distance(line[k + 1]) < want {
                done += line[k].distance(line[k + 1]);
                k += 1;
            }
            let (a, b) = (line[k], line[(k + 1).min(line.len() - 1)]);
            pts.push(a.lerp(b, ((want - done) / a.distance(b).max(1e-6)).clamp(0.0, 1.0)).into());
        }
        pts.push(line[line.len() - 1].into());
        Self { pts, step }
    }
    pub fn len(&self) -> f32 {
        self.step * (self.pts.len() - 1) as f32
    }
    pub(crate) fn is_sound(&self) -> bool {
        self.pts.len() > 1 && self.step > 0.0 && self.pts.iter().flatten().all(|v| v.is_finite())
    }
    pub fn is_empty(&self) -> bool {
        self.pts.len() < 2
    }
    #[inline]
    fn seg(&self, s: f32) -> (usize, f32) {
        let q = (s / self.step).clamp(0.0, (self.pts.len() - 1) as f32);
        let i = (q as usize).min(self.pts.len() - 2);
        (i, q - i as f32)
    }
    #[inline]
    pub fn at(&self, s: f32) -> Vec2 {
        let (i, t) = self.seg(s);
        Vec2::from(self.pts[i]).lerp(self.pts[i + 1].into(), t)
    }
    /// Ort und Richtung vom Anfang zum Ende. Die Richtung dreht sich stetig
    pub fn look(&self, s: f32) -> (Vec2, Vec2) {
        let (i, t) = self.seg(s);
        let p = |k: usize| Vec2::from(self.pts[k]);
        let d = |k: usize| p(k + 1) - p(k);
        let own = d(i);
        let way = if t > 0.5 {
            own.lerp(if i + 2 < self.pts.len() { d(i + 1) } else { own }, t - 0.5)
        } else {
            own.lerp(if i > 0 { d(i - 1) } else { own }, 0.5 - t)
        };
        (p(i).lerp(p(i + 1), t), way.normalize_or(Vec2::X))
    }
    /// Nächste Stelle: Strecke und Abstand
    pub fn nearest(&self, p: Vec2) -> (f32, f32) {
        let mut best = (0.0, f32::MAX);
        for (i, w) in self.pts.windows(2).enumerate() {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
            let d = p.distance_squared(a.lerp(b, t));
            if d < best.1 {
                best = ((i as f32 + t) * self.step, d);
            }
        }
        (best.0, best.1.sqrt())
    }
    /// Das Stück dazwischen
    pub fn part(&self, from: f32, to: f32) -> Self {
        let mut v = vec![self.at(from)];
        let (a, b) = ((from / self.step).floor() as usize + 1, (to / self.step).ceil() as usize);
        v.extend((a..b.min(self.pts.len())).map(|i| Vec2::from(self.pts[i])));
        v.push(self.at(to));
        v.dedup_by(|a, b| a.distance(*b) < 1e-3);
        if v.len() < 2 {
            v.push(v[0] + Vec2::X * 1e-3);
        }
        Self::along(&v)
    }
    /// Wo sich zwei Linien schneiden: Strecke auf dieser und auf der anderen
    pub fn crossings(&self, o: &Self) -> Vec<(f32, f32)> {
        let mut out = vec![];
        for (i, v) in self.pts.windows(2).enumerate() {
            let (a, r) = (Vec2::from(v[0]), Vec2::from(v[1]) - Vec2::from(v[0]));
            for (j, w) in o.pts.windows(2).enumerate() {
                let (c, q) = (Vec2::from(w[0]), Vec2::from(w[1]) - Vec2::from(w[0]));
                let d = r.perp_dot(q);
                // Fast gleich gerichtet: Sie liegen aufeinander und schneiden sich nicht
                if d.abs() < 0.03 * r.length() * q.length() + 1e-6 {
                    continue;
                }
                let (t, u) = ((c - a).perp_dot(q) / d, (c - a).perp_dot(r) / d);
                if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                    out.push(((i as f32 + t) * self.step, (j as f32 + u) * o.step));
                }
            }
        }
        out
    }
    pub fn bounds(&self) -> (Vec2, Vec2) {
        let all = || self.pts.iter().map(|p| Vec2::from(*p));
        (all().fold(Vec2::MAX, Vec2::min), all().fold(Vec2::MIN, Vec2::max))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smooth_and_even() {
        let p = [Vec2::ZERO, Vec2::new(30.0, 5.0), Vec2::new(34.0, 40.0), Vec2::new(90.0, 44.0)];
        let c = Curve::through(&p);
        assert!(p.iter().all(|p| c.nearest(*p).1 < 0.1));
        assert!(c.len() > 120.0 && c.len() < 145.0, "{}", c.len());
        let n = 400;
        let at = |i: usize| c.look(c.len() * i as f32 / n as f32);
        assert!((1..=n).all(|i| at(i).1.dot(at(i - 1).1) > 0.98 && at(i).0.distance(at(i - 1).0) < 0.4));
        let (a, b) = (c.part(0.0, 50.0), c.part(50.0, c.len()));
        assert!((a.len() + b.len() - c.len()).abs() < 0.1);
        assert!(a.at(a.len()).distance(b.at(0.0)) < 1e-3);
        let o = Curve::along(&[Vec2::new(60.0, 0.0), Vec2::new(60.0, 80.0)]);
        let x = c.crossings(&o);
        assert!(x.len() == 1 && c.at(x[0].0).distance(o.at(x[0].1)) < 0.05);
    }
    #[test]
    fn every_line_has_two_ends() {
        for p in [vec![], vec![Vec2::ONE], vec![Vec2::ONE; 9], vec![Vec2::MIN, Vec2::MAX], vec![Vec2::NAN; 4]] {
            let c = Curve::through(&p);
            assert!((2..=MOST + 1).contains(&c.pts.len()), "{p:?}");
        }
    }
}

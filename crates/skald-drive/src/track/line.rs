//! Ideallinie: der Weg zwischen den Rändern mit der kleinsten Krümmung. Ein konvexes Problem mit Grenzen, gelöst mit
//! einer Barriere und Newton-Schritten. Jeder Schritt ist ein Bandgleichungssystem, das dauert Mikrosekunden.
use super::road::Road;
use glam::{Vec2, Vec3};

/// Punkte der Linie, gleich weit auseinander entlang der Mittellinie
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub step: f32,
    /// Meter neben der Mitte
    pub t: Vec<f32>,
    pub p: Vec<Vec3>,
    /// Krümmung der Linie, rechts positiv
    pub k: Vec<f32>,
    /// Krümmung nach oben: in einer Senke positiv
    pub up: Vec<f32>,
    pub bank: Vec<f32>,
    pub slope: Vec<f32>,
    /// Weg auf der Linie bis zum nächsten Punkt
    pub dist: Vec<f32>,
    pub closed: bool,
}

/// `half`: halbe Breite des Autos mit Sicherheit
pub fn best(r: &Road, half: f32) -> Line {
    let m = (r.len / 4.0).round().max(8.0) as usize;
    let step = r.len / m as f32;
    let closed = r.desc.closed;
    // Ein Rundkurs wird mit Überlappung gelöst, der Rand fällt dann weg
    let more = if closed { m.min(110) } else { 0 };
    let n = m + 2 * more + if closed { 0 } else { 1 };
    let at: Vec<_> = (0..n).map(|i| r.at(r.wrap((i as f32 - more as f32) * step))).collect();
    let c: Vec<Vec2> = at.iter().map(|a| Vec2::new(a.p.x, a.p.z)).collect();
    let right: Vec<Vec2> = at.iter().map(|a| a.right()).collect();
    let mut ends = vec![[0.0f64; 2]; n];
    for i in 0..n {
        let extra = [0, 1].map(|s| match at[i].kerb[s] {
            0 => 0.0,
            k => (r.kerbs[k as usize - 1].desc.width * 0.55).min(0.8),
        });
        let room = (at[i].half - half).max(0.15);
        ends[i] = [-(room + extra[0]) as f64, (room + extra[1]) as f64];
    }
    let mut t = vec![0.0f64; n];
    for round in 0..4 {
        let place = |i: usize, t: &[f64]| c[i] + right[i] * t[i] as f32;
        // Rest der Krümmung je Punkt: a·t[i−1] − 2·t[i] + b·t[i+1] + d, mal Gewicht
        let mut rows = vec![[0.0f64; 5]; n];
        for i in 1..n - 1 {
            let ds = (place(i + 1, &t) - place(i - 1, &t)).length() as f64 * 0.5 / step as f64;
            let w = 1.0 / ds.max(0.3).powi(2);
            let e = right[i];
            let d = (c[i - 1] - c[i] * 2.0 + c[i + 1]).dot(e) as f64;
            rows[i] = [right[i - 1].dot(e) as f64 * w, -2.0 * w, right[i + 1].dot(e) as f64 * w, d * w, 0.0];
        }
        solve(&mut t, &rows, &ends, if round == 0 { 1.0 } else { 1e-3 });
    }
    let list: Vec<f32> = t[more..more + m + if closed { 0 } else { 1 }].iter().map(|t| *t as f32).collect();
    finish(r, list, step)
}
fn solve(t: &mut [f64], rows: &[[f64; 5]], ends: &[[f64; 2]], start: f64) {
    let n = t.len();
    // Etwas Zug zur kürzeren Linie hält lange Geraden ruhig
    const PULL: f64 = 2e-5;
    let mut mu = start * 1e-2;
    while mu > 2e-8 {
        for _ in 0..6 {
            let mut g = vec![0.0; n];
            let mut h = vec![[0.0; 3]; n];
            for i in 1..n - 1 {
                let r = &rows[i];
                let v = r[0] * t[i - 1] + r[1] * t[i] + r[2] * t[i + 1] + r[3];
                for a in 0..3 {
                    g[i - 1 + a] += r[a] * v;
                    for b in a..3 {
                        h[i - 1 + a][b - a] += r[a] * r[b];
                    }
                }
            }
            for i in 0..n {
                if i + 1 < n {
                    let d = t[i + 1] - t[i];
                    g[i] -= PULL * d;
                    g[i + 1] += PULL * d;
                    h[i][0] += PULL;
                    h[i + 1][0] += PULL;
                    h[i][1] -= PULL;
                }
                let (a, b) = (t[i] - ends[i][0], ends[i][1] - t[i]);
                g[i] += mu * (1.0 / b - 1.0 / a);
                h[i][0] += mu * (1.0 / (a * a) + 1.0 / (b * b)) + 1e-12;
            }
            let d = band(&mut h, &g);
            // Nicht bis an den Rand
            let mut far = 1.0f64;
            for i in 0..n {
                let room = if d[i] > 0.0 { ends[i][1] - t[i] } else { t[i] - ends[i][0] };
                far = far.min(0.95 * room / d[i].abs().max(1e-12));
            }
            (0..n).for_each(|i| t[i] += d[i] * far);
            if far == 1.0 && d.iter().all(|d| d.abs() < 1e-3) {
                break;
            }
        }
        mu *= 0.2;
    }
}
/// Löst H·x = −g für ein symmetrisches Band aus Diagonale und zwei Nebendiagonalen
fn band(h: &mut [[f64; 3]], g: &[f64]) -> Vec<f64> {
    let n = g.len();
    let mut x: Vec<f64> = g.iter().map(|g| -g).collect();
    for i in 0..n {
        for k in 1..3.min(n - i) {
            let f = h[i][k] / h[i][0];
            for j in k..3 {
                h[i + k][j - k] -= f * h[i][j];
            }
            x[i + k] -= f * x[i];
        }
    }
    for i in (0..n).rev() {
        for k in 1..3.min(n - i) {
            x[i] -= h[i][k] * x[i + k];
        }
        x[i] /= h[i][0];
    }
    x
}
fn finish(r: &Road, t: Vec<f32>, step: f32) -> Line {
    let (n, closed) = (t.len(), r.desc.closed);
    let p: Vec<Vec3> = t.iter().enumerate().map(|(i, t)| r.point(i as f32 * step, *t)).collect();
    let mut l = Line { step, closed, dist: vec![0.0; n], k: vec![0.0; n], up: vec![0.0; n], ..Default::default() };
    for i in 0..n {
        let (a, b) = if closed { ((i + n - 1) % n, (i + 1) % n) } else { (i.max(1) - 1, (i + 1).min(n - 1)) };
        l.dist[i] = p[b].distance(p[i]);
        let (u, v) = (p[i] - p[a], p[b] - p[i]);
        let (lu, lv) = (Vec2::new(u.x, u.z).length().max(1e-3), Vec2::new(v.x, v.z).length().max(1e-3));
        let mean = (lu + lv) * 0.5;
        if a != i && b != i {
            l.k[i] = Vec2::new(u.x, u.z).perp_dot(Vec2::new(v.x, v.z)) / (lu * lv * mean);
            l.up[i] = (v.y / lv - u.y / lu) / mean;
        }
        let c = r.at(i as f32 * step);
        l.bank.push(c.bank);
        l.slope.push(c.slope);
    }
    // Einzelne Punkte zittern, gefahren wird über mehrere
    let blur = |v: &Vec<f32>| -> Vec<f32> {
        let at = |i: isize| {
            if closed { v[i.rem_euclid(n as isize) as usize] } else { v[i.clamp(0, n as isize - 1) as usize] }
        };
        (0..n as isize).map(|i| (at(i - 1) + 2.0 * at(i) + at(i + 1)) * 0.25).collect()
    };
    (l.k, l.up) = (blur(&l.k), blur(&blur(&l.up)));
    (l.t, l.p) = (t, p);
    l
}
impl Line {
    /// Zahl und Anteil zum nächsten Punkt an der Stelle `s`
    pub fn index(&self, s: f32) -> (usize, usize, f32) {
        let (n, x) = (self.t.len(), (s / self.step).max(0.0));
        let i = (x as usize) % n;
        let j = if i + 1 < n {
            i + 1
        } else if self.closed {
            0
        } else {
            i
        };
        (i, j, x.fract())
    }
    pub fn read(&self, v: &[f32], s: f32) -> f32 {
        let (i, j, x) = self.index(s);
        v[i] + (v[j] - v[i]) * x
    }
}

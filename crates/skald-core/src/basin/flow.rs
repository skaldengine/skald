//! Flachwassergleichungen auf versetztem Raster, explizit und impulserhaltend (Stelling und Duinmeijer 2003). Deshalb
//! laufen Brandungswellen und Dammbrüche mit der richtigen Geschwindigkeit, und kein Tropfen geht verloren. Nasse und
//! trockene Zellen brauchen keine Sonderfälle: Entscheidend ist, was auf der Kante zwischen ihnen Platz hat.
use super::grid::{DRY, Grid};
use rayon::prelude::*;

const G: f32 = 9.81;
/// Schneller fließt nichts, m/s
const RUSH: f32 = 14.0;
/// So viele Zeilen rechnet ein Thread am Stück
const ROWS: usize = 24;

/// Zwischenspeicher eines Schritts
#[derive(Default)]
pub struct Work {
    a: Vec<f32>,
    b: Vec<f32>,
    keep: Vec<f32>,
    /// Je Zeile die Spalten, in denen etwas fließen kann
    pub span: Vec<(usize, usize)>,
    /// Ab dieser Spalte und Zeile ist Schluss: Dorthin fließt nichts
    stop: (usize, usize),
}

/// Was für die Kante zwischen zwei Zellen gilt
struct Face {
    /// Platz für Wasser auf der Kante, 0 = keiner
    room: f32,
    /// Unterschied der Spiegel, der es antreibt
    drop: f32,
}
#[inline(always)]
fn face(b0: f32, h0: f32, b1: f32, h1: f32) -> Face {
    let (z0, z1, sill) = (b0 + h0, b1 + h1, b0.max(b1));
    let room = z0.max(z1) - sill;
    // Die höhere Seite muss auch Wasser haben
    let source = if z0 > z1 { h0 } else { h1 };
    Face { room: if source > DRY { room.max(0.0) } else { 0.0 }, drop: z0.max(sill) - z1.max(sill) }
}

/// Neue Geschwindigkeit auf einer Kante. `adv`: Weg des Impulses mal Tiefe
#[inline(always)]
fn speed(u: f32, f: &Face, mean: f32, adv: f32, dt: f32, cell: f32, rough: f32) -> f32 {
    // Geteilt durch die mittlere Tiefe bleibt der Impuls erhalten, erst dann läuft ein Schwall richtig schnell
    let v = u - dt * adv / mean.max(0.03) + dt * G * f.drop / cell;
    let deep = mean.max(f.room).max(0.03);
    let drag = rough * (0.003 + 0.0012 / deep);
    let v = v / (1.0 + dt * drag * v.abs() / deep);
    if f.room <= DRY * 0.5 { 0.0 } else { v.clamp(-RUSH, RUSH) }
}
/// Durchfluss: Es fließt, was auf der Seite steht, aus der es kommt, und nur so viel, wie unter das Tor passt
#[inline(always)]
fn flux(u: f32, z0: f32, z1: f32, sill: f32, lid: f32) -> f32 {
    let from = if u > 0.0 { z0 } else { z1 };
    u * (from.min(lid) - sill).max(0.0)
}

impl Work {
    pub fn new(n: usize, nz: usize) -> Self {
        Self { a: vec![0.0; n], b: vec![0.0; n], keep: vec![1.0; n], span: vec![(0, 0); nz], stop: (0, 0) }
    }
    /// Nasse Zellen suchen. Gibt größte Tiefe und größte Geschwindigkeit zurück. `x`, `z`: Grenzen der Umgebung
    pub fn scan(&mut self, g: &Grid, x: (usize, usize), z: (usize, usize)) -> (f32, f32) {
        let nx = g.nx;
        self.stop = (x.1.min(nx - 1), z.1.min(g.nz - 1));
        let rows: Vec<(usize, usize, f32, f32)> = (0..g.nz)
            .into_par_iter()
            .with_min_len(ROWS)
            .map(|j| {
                if j < z.0.max(1) || j >= z.1.min(g.nz - 1) {
                    return (0, 0, 0.0, 0.0);
                }
                let (lo, hi) = (x.0.max(1), x.1.min(nx - 1));
                let row = &g.h[j * nx..(j + 1) * nx];
                let near = |k: usize| row[k] > DRY * 0.25;
                let (Some(a), Some(b)) = ((lo..hi).find(|k| near(*k)), (lo..hi).rfind(|k| near(*k))) else {
                    return (0, 0, 0.0, 0.0);
                };
                let deep = row[a..=b].iter().fold(0.0f32, |m, h| m.max(*h));
                let fast = |v: &[f32]| v[j * nx + a..=j * nx + b].iter().fold(0.0f32, |m, h| m.max(h.abs()));
                ((a - 1).max(lo), (b + 2).min(hi), deep, fast(&g.u).max(fast(&g.w)))
            })
            .collect();
        for (s, r) in self.span.iter_mut().zip(&rows) {
            *s = (r.0, r.1);
        }
        // Nachbarzeilen gehören dazu, dorthin läuft es
        let wide = |j: usize| {
            let near = &rows[j.saturating_sub(1)..(j + 2).min(rows.len())];
            let wet = || near.iter().filter(|r| r.1 > r.0);
            (wet().map(|r| r.0).min().unwrap_or(0), wet().map(|r| r.1).max().unwrap_or(0))
        };
        for j in 1..g.nz - 1 {
            self.span[j] = wide(j);
        }
        rows.iter().fold((0.0, 0.0), |m, r| (m.0.max(r.2), m.1.max(r.3)))
    }
    pub fn step(&mut self, g: &mut Grid, dt: f32, rough: f32) {
        self.momentum(g, dt, rough);
        self.limit(g, dt);
        self.apply(g, dt);
    }

    /// Geschwindigkeiten aus Gefälle, Trägheit und Reibung
    fn momentum(&mut self, g: &mut Grid, dt: f32, rough: f32) {
        let (nx, cell) = (g.nx, g.cell);
        let Grid { bed, lid, h, u, w, qx, qz, .. } = g;
        let (bed, lid, h) = (&bed[..], &lid[..], &h[..]);
        let (span, stop) = (&self.span, self.stop);
        {
            let (u, qx, qz) = (&u[..], &qx[..], &qz[..]);
            let rows = self.a.par_chunks_mut(nx).enumerate().with_min_len(ROWS);
            rows.for_each(|(j, out)| {
                let (lo, hi) = span[j];
                out.fill(0.0);
                for i in lo..hi.min(stop.0 - 1) {
                    let k = j * nx + i;
                    let f = face(bed[k], h[k], bed[k + 1], h[k + 1]);
                    let (l, r) = ((qx[k - 1] + qx[k]) * 0.5, (qx[k] + qx[k + 1]) * 0.5);
                    let (s, n) = ((qz[k - nx] + qz[k + 1 - nx]) * 0.5, (qz[k] + qz[k + 1]) * 0.5);
                    let adv = l.max(0.0) * (u[k] - u[k - 1])
                        + r.min(0.0) * (u[k + 1] - u[k])
                        + s.max(0.0) * (u[k] - u[k - nx])
                        + n.min(0.0) * (u[k + nx] - u[k]);
                    out[i] = speed(u[k], &f, (h[k] + h[k + 1]) * 0.5, adv / cell, dt, cell, rough);
                }
            });
        }
        {
            let (w, qx, qz) = (&w[..], &qx[..], &qz[..]);
            let rows = self.b.par_chunks_mut(nx).enumerate().with_min_len(ROWS);
            rows.for_each(|(j, out)| {
                let (lo, hi) = if j + 1 < stop.1 { span[j] } else { (0, 0) };
                out.fill(0.0);
                for i in lo..hi {
                    let k = j * nx + i;
                    let f = face(bed[k], h[k], bed[k + nx], h[k + nx]);
                    let (s, n) = ((qz[k - nx] + qz[k]) * 0.5, (qz[k] + qz[k + nx]) * 0.5);
                    let (l, r) = ((qx[k - 1] + qx[k - 1 + nx]) * 0.5, (qx[k] + qx[k + nx]) * 0.5);
                    let adv = s.max(0.0) * (w[k] - w[k - nx])
                        + n.min(0.0) * (w[k + nx] - w[k])
                        + l.max(0.0) * (w[k] - w[k - 1])
                        + r.min(0.0) * (w[k + 1] - w[k]);
                    out[i] = speed(w[k], &f, (h[k] + h[k + nx]) * 0.5, adv / cell, dt, cell, rough);
                }
            });
        }
        std::mem::swap(u, &mut self.a);
        std::mem::swap(w, &mut self.b);
        let q = |q: &mut Vec<f32>, v: &[f32], next: usize| {
            q.par_chunks_mut(nx).zip(v.par_chunks(nx)).enumerate().with_min_len(ROWS).for_each(|(j, (q, v))| {
                let (lo, hi) = span[j];
                q.fill(0.0);
                for i in lo..hi {
                    let k = j * nx + i;
                    let (b0, b1) = (bed[k], bed[k + next]);
                    let roof = lid[k].min(lid[k + next]);
                    q[i] = flux(v[i], b0 + h[k], b1 + h[k + next], b0.max(b1), roof);
                }
            });
        };
        q(qx, u, 1);
        q(qz, w, nx);
    }

    /// Keine Zelle gibt mehr her, als sie hat
    fn limit(&mut self, g: &mut Grid, dt: f32) {
        let nx = g.nx;
        let (qx, qz, h, span) = (&g.qx, &g.qz, &g.h, &self.span);
        let k = dt / g.cell;
        self.keep.par_chunks_mut(nx).enumerate().with_min_len(ROWS).for_each(|(j, out)| {
            let (lo, hi) = span[j];
            out.fill(1.0);
            for i in lo..hi {
                let c = j * nx + i;
                let gone = (qx[c].max(0.0) - qx[c - 1].min(0.0) + qz[c].max(0.0) - qz[c - nx].min(0.0)) * k;
                out[i] = if gone > h[c] { h[c] / gone.max(1e-9) } else { 1.0 };
            }
        });
        let keep = &self.keep;
        let scale = |q: &mut Vec<f32>, next: usize| {
            q.par_chunks_mut(nx).enumerate().with_min_len(ROWS).for_each(|(j, q)| {
                let (lo, hi) = span[j];
                for i in lo..hi {
                    let c = j * nx + i;
                    q[i] *= if q[i] > 0.0 { keep[c] } else { keep[c + next] };
                }
            });
        };
        scale(&mut g.qx, 1);
        scale(&mut g.qz, nx);
    }

    fn apply(&mut self, g: &mut Grid, dt: f32) {
        let (nx, k) = (g.nx, dt / g.cell);
        let (qx, qz, span) = (&g.qx, &g.qz, &self.span);
        g.h.par_chunks_mut(nx).enumerate().with_min_len(ROWS).for_each(|(j, h)| {
            let (lo, hi) = span[j];
            for i in lo..hi {
                let c = j * nx + i;
                h[i] = (h[i] + (qx[c - 1] - qx[c] + qz[c - nx] - qz[c]) * k).max(0.0);
            }
        });
    }
}

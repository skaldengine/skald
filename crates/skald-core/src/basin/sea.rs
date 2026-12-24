//! Der Rand zum offenen Wasser: Ein Streifen, in dem das Raster allmählich in das übergeht, was draußen gilt. Gezeiten
//! und Dünung kommen so herein, zurücklaufende Wellen verschwinden darin.
use super::grid::Grid;
use glam::Vec2;
use rayon::prelude::*;
use skald_render::{Sea, Swell};

/// Breite des Streifens in Metern
pub const BELT: f32 = 14.0;

/// Drehung einer Welle von Zelle zu Zelle, erspart Sinus und Kosinus je Zelle
#[derive(Clone, Copy)]
struct Turn {
    sin: f32,
    cos: f32,
    /// Sinus und Kosinus eines Schritts
    step: (f32, f32),
    amp: f32,
    dir: Vec2,
}

/// Anteil des offenen Wassers in dieser Zelle: 1 am Rand, 0 im Innern
pub fn share(d: f32) -> f32 {
    let t = (1.0 - d / BELT).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Wellen des offenen Wassers: Züge einer Dünung und der Seegang aus dem Wind
type Waves<'a> = (Option<&'a Swell>, Option<&'a Sea>);

/// `level`: Stand des offenen Wassers. `x`, `z`: Grenzen der Umgebung, in der gerechnet wird
pub fn meet(g: &mut Grid, (swell, sea): Waves, level: f32, dt: f32, x: (usize, usize), z: (usize, usize)) {
    let (nx, nz, cell, corner) = (g.nx, g.nz, g.cell, g.corner);
    let wide = ((BELT / cell).ceil() as usize).min(nx / 3).min(nz / 3).max(2);
    let Grid { bed, h, u, w, .. } = g;
    let bed = &bed[..];
    let rows = h.par_chunks_mut(nx).zip(u.par_chunks_mut(nx)).zip(w.par_chunks_mut(nx)).enumerate();
    rows.with_min_len(16).for_each(|(j, ((h, u), w))| {
        if j < z.0 || j >= z.1 {
            return;
        }
        let dz = j.min(nz - 1 - j);
        let parts = if dz < wide { vec![(0, nx)] } else { vec![(0, wide), (nx - wide, nx)] };
        for (a, b) in parts {
            let (a, b) = (a.max(x.0), b.min(x.1));
            if a >= b {
                continue;
            }
            let at = corner + (Vec2::new(a as f32, j as f32) + 0.5) * cell;
            let mut waves: Vec<Turn> = swell.map_or(vec![], |s| s.now.iter().map(|t| turn(t, at, cell)).collect());
            for i in a..b {
                let (y, v) = both(sum(&mut waves), sea, at + Vec2::X * ((i - a) as f32 * cell));
                let k = j * nx + i;
                let deep = level - bed[k];
                if deep <= 0.0 {
                    continue;
                }
                // Im Flachen gilt die Dünung des tiefen Wassers nicht mehr
                let calm = (deep / 3.0).min(1.0);
                let d = dz.min(i).min(nx - 1 - i) as f32 * cell;
                let r = share(d);
                let r = if d < cell * 1.5 { 1.0 } else { 1.0 - (-r * 9.0 * dt).exp() } * calm;
                let (y, v) = (y * calm, v * calm * (9.81 / deep.max(0.5)).sqrt());
                h[i] += ((deep + y).max(0.0) - h[i]) * r;
                u[i] += (v.x - u[i]) * r;
                w[i] += (v.y - w[i]) * r;
            }
        }
    });
}
/// Das ganze Becken so, als liefe die Dünung schon lange herein. Zum Ufer hin läuft sie aus
pub fn roll(g: &mut Grid, swell: Option<&Swell>, sea: Option<&Sea>, level: f32) {
    let (nx, cell, corner) = (g.nx, g.cell, g.corner);
    let Grid { bed, h, u, w, .. } = g;
    let rows = h.par_chunks_mut(nx).zip(u.par_chunks_mut(nx)).zip(w.par_chunks_mut(nx)).zip(bed.par_chunks(nx));
    rows.enumerate().for_each(|(j, (((h, u), w), bed))| {
        let at = corner + Vec2::new(0.5, j as f32 + 0.5) * cell;
        let mut waves: Vec<Turn> = swell.map_or(vec![], |s| s.now.iter().map(|t| turn(t, at, cell)).collect());
        for i in 0..nx {
            let (y, v) = both(sum(&mut waves), sea, at + Vec2::X * (i as f32 * cell));
            let deep = level - bed[i];
            if deep <= 0.0 || h[i] <= 0.0 {
                continue;
            }
            let calm = (deep / 4.0).min(1.0);
            h[i] = (deep + y * calm).max(0.0);
            let v = v * calm * (9.81 / deep.max(0.5)).sqrt();
            (u[i], w[i]) = (v.x, v.y);
        }
    });
}
/// Zur Dünung kommt, was der Wind am Ort `p` aufwirft
#[inline]
fn both((y, v): (f32, Vec2), sea: Option<&Sea>, p: Vec2) -> (f32, Vec2) {
    sea.map_or((y, v), |s| {
        let (h, w) = s.quick(p);
        (y + h, v + w)
    })
}
/// Auslenkung und Strömung aller Wellen in dieser Zelle, danach eine Zelle weiter
fn sum(waves: &mut [Turn]) -> (f32, Vec2) {
    let (mut y, mut v) = (0.0, Vec2::ZERO);
    for t in waves {
        y += t.cos * t.amp;
        v += t.dir * (t.cos * t.amp);
        (t.sin, t.cos) = (t.sin * t.step.1 + t.cos * t.step.0, t.cos * t.step.1 - t.sin * t.step.0);
    }
    (y, v)
}
fn turn(t: &skald_render::Train, at: Vec2, cell: f32) -> Turn {
    let k = Vec2::from(t.k);
    let (sin, cos) = (k.dot(at) + t.shift).sin_cos();
    Turn { sin, cos, step: (k.x * cell).sin_cos(), amp: t.amp, dir: k / k.length() }
}
/// Über den Rand läuft alles davon
pub fn leave(g: &mut Grid) {
    let (nx, nz) = (g.nx, g.nz);
    for i in 0..nx {
        g.h[nx + i] = 0.0;
        g.h[(nz - 2) * nx + i] = 0.0;
    }
    for j in 0..nz {
        g.h[j * nx + 1] = 0.0;
        g.h[j * nx + nx - 2] = 0.0;
    }
}

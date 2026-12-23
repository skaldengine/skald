//! Karte der Mulden: Stellen, die tiefer liegen als ihre Umgebung und flach genug sind, dass Wasser stehen bleibt.
use crate::{assets::Height, land::Country};
use glam::Vec2;
use skald_render::Soil;

/// Feiner wird die Karte nicht
const MOST: usize = 768;

pub fn soil(h: &Height) -> Soil {
    let (corner, width, n) = h.area();
    let n = n.clamp(2, MOST);
    let step = width / n as f32;
    let land = h.soil::<Country>();
    let at = |i: usize, j: usize| {
        let p = corner + Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * step;
        // Ein Land kennt sein Raster schon, das reicht für Mulden
        land.as_ref().map_or_else(|| h.at(p.x, p.y), |c| c.land.field.linear(p))
    };
    let y: Vec<f32> = (0..n * n).map(|k| at(k % n, k / n)).collect();
    let (small, big) = (blur(&y, n, (1.6 / step).ceil() as usize), blur(&y, n, (5.0 / step).ceil() as usize));
    let cells = (0..n * n)
        .map(|k| {
            let hollow = (small[k] - y[k]) / 0.10 + (big[k] - y[k]) / 0.45;
            let next = |i: usize, j: usize| y[j.min(n - 1) * n + i.min(n - 1)] - y[k];
            let slope = Vec2::new(next(k % n + 1, k / n), next(k % n, k / n + 1)).length() / step;
            let flat = 1.0 - ((slope - 0.03) / 0.22).clamp(0.0, 1.0);
            [y[k], ((0.38 + hollow * 0.5) * flat).clamp(0.0, 1.0)]
        })
        .collect();
    Soil { n: n as u32, corner, step, cells }
}
/// Mittel über ein Quadrat mit dem halben Maß `r`, erst längs, dann quer
fn blur(y: &[f32], n: usize, r: usize) -> Vec<f32> {
    let line = |src: &[f32], at: fn(usize, usize, usize) -> usize| {
        let (mut out, mut sum) = (vec![0.0; n * n], vec![0.0f64; n + 1]);
        for a in 0..n {
            for b in 0..n {
                sum[b + 1] = sum[b] + src[at(a, b, n)] as f64;
            }
            for b in 0..n {
                let (lo, hi) = (b.saturating_sub(r), (b + r + 1).min(n));
                out[at(a, b, n)] = ((sum[hi] - sum[lo]) / (hi - lo) as f64) as f32;
            }
        }
        out
    };
    line(&line(y, |a, b, n| a * n + b), |a, b, n| b * n + a)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn water_gathers_in_hollows() {
        let n = 65;
        let y = (0..n * n).map(|k| {
            let (i, j) = ((k % n) as f32 - 32.0, (k / n) as f32 - 32.0);
            -0.4 * (-(i * i + j * j) / 18.0).exp()
        });
        let s = soil(&Height::new(n, -16.0, 0.5, y.collect()));
        let at = |x: f32, z: f32| {
            let (i, j) = (((x - s.corner.x) / s.step) as usize, ((z - s.corner.y) / s.step) as usize);
            s.cells[j * s.n as usize + i][1]
        };
        assert!(at(0.0, 0.0) > 0.7 && at(10.0, 10.0) < 0.45, "{} {}", at(0.0, 0.0), at(10.0, 10.0));
    }
}

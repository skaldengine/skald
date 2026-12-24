//! Wie viel vom Bild ein Stück Netz verdeckt: sein Schattenriss aus mehreren Richtungen, auf ein kleines Raster gemalt.
//! Anders als die Oberfläche zählt er keine Beulen und nichts doppelt, was hintereinander liegt.
use glam::{Vec2, Vec3};

/// Zeilen und Spalten des Rasters: eine Zeile passt in eine Zahl
const SIDE: usize = 64;
/// Richtungen, aus denen gemessen wird
const WAYS: usize = 7;

/// Fester Ausschnitt: Nur was mit demselben gemessen wurde, lässt sich genau vergleichen
#[derive(Clone, Copy, Debug)]
pub(super) struct Shadow {
    pub mid: Vec3,
    pub reach: f32,
}

impl Shadow {
    /// Kugel um diese Punkte
    pub fn around(points: impl Iterator<Item = Vec3> + Clone) -> Self {
        let (lo, hi) = points.clone().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
        let mid = (lo + hi) * 0.5;
        Self { mid, reach: points.map(|p| p.distance(mid)).fold(1e-6, f32::max) }
    }

    /// Mittlere verdeckte Fläche in m²
    pub fn size(&self, tris: impl Iterator<Item = [Vec3; 3]> + Clone) -> f32 {
        let mut lit = 0;
        for k in 0..WAYS {
            // Schief zu allen Achsen, sonst fiele ein gerader Pfosten genau zwischen zwei Spalten
            let (z, turn) = ((k as f32 + 0.5) / WAYS as f32, k as f32 * 2.4 + 0.7);
            let flat = (1.0 - z * z).sqrt();
            let way = Vec3::new(turn.cos() * flat, turn.sin() * flat, z);
            let (a, b) = way.any_orthonormal_pair();
            let (s, c) = (k as f32 * 0.9 + 0.3).sin_cos();
            let (u, v) = (a * c + b * s, b * c - a * s);
            let scale = SIDE as f32 * 0.5 / self.reach;
            let place = |p: Vec3| Vec2::new((p - self.mid).dot(u), (p - self.mid).dot(v)) * scale + SIDE as f32 * 0.5;
            let mut rows = [0u64; SIDE];
            tris.clone().for_each(|t| paint(&mut rows, t.map(place)));
            lit += rows.iter().map(|r| r.count_ones()).sum::<u32>();
        }
        let cell = 2.0 * self.reach / SIDE as f32;
        lit as f32 * cell * cell / WAYS as f32
    }
}

/// Zellen, deren Mitte im Dreieck liegt
fn paint(rows: &mut [u64; SIDE], t: [Vec2; 3]) {
    let lo = t[0].y.min(t[1].y).min(t[2].y);
    let hi = t[0].y.max(t[1].y).max(t[2].y);
    let line = |y: f32| (y - 0.5).ceil().clamp(0.0, SIDE as f32) as usize;
    for (y, row) in rows.iter_mut().enumerate().take(line(hi)).skip(line(lo)) {
        let at = y as f32 + 0.5;
        let (mut l, mut r) = (f32::MAX, f32::MIN);
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if (a.y <= at) != (b.y <= at) {
                let x = a.x + (at - a.y) / (b.y - a.y) * (b.x - a.x);
                (l, r) = (l.min(x), r.max(x));
            }
        }
        *row |= below(line(r)) & !below(line(l));
    }
}
/// Die ersten `n` Spalten
fn below(n: usize) -> u64 {
    if n >= SIDE { u64::MAX } else { (1 << n) - 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Quader als zwölf Dreiecke
    fn block(half: Vec3) -> Vec<[Vec3; 3]> {
        let mut out = vec![];
        for k in 0..3 {
            let (n, u, v) = (Vec3::AXES[k], Vec3::AXES[(k + 1) % 3], Vec3::AXES[(k + 2) % 3]);
            for s in [-1.0, 1.0] {
                let p = |a: f32, b: f32| (n * s + u * a + v * b) * half;
                out.push([p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0)]);
                out.push([p(-1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)]);
            }
        }
        out
    }
    /// Ein gewölbter Körper verdeckt im Mittel ein Viertel seiner Oberfläche (Cauchy)
    #[test]
    fn a_block_hides_a_quarter_of_its_surface() {
        for half in [Vec3::ONE, Vec3::new(1.0, 0.6, 0.3), Vec3::new(2.0, 0.04, 0.05)] {
            let t = block(half);
            let s = Shadow::around(t.iter().flatten().copied());
            let want = (half.x * half.y + half.y * half.z + half.z * half.x) * 2.0;
            let got = s.size(t.iter().copied());
            assert!((got / want - 1.0).abs() < 0.18, "{half}: {got} instead of {want}");
        }
    }
    #[test]
    fn what_lies_behind_counts_once() {
        let t = block(Vec3::ONE);
        let s = Shadow::around(t.iter().flatten().copied());
        let twice = t.iter().copied().chain(t.iter().copied());
        assert_eq!(s.size(t.iter().copied()), s.size(twice));
    }
}

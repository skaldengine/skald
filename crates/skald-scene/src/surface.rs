//! Oberflächen von Modellen, auf denen Bewuchs stehen kann.
use super::Rng;
use glam::{Mat4, Vec3};
use rayon::prelude::*;
use std::sync::Arc;

/// Ein Modell an seinem Platz. Seine Dreiecke gehören allen, die es zeigen
struct Part {
    tris: Arc<Vec<[Vec3; 3]>>,
    at: Mat4,
    /// Nummer seines ersten Dreiecks in der ganzen Oberfläche
    first: u32,
}
/// Flächen von Modellen in der Welt, auf denen etwas stehen kann. Eine Felswand hat Millionen Dreiecke, deshalb merkt
/// sie sich nur die Nummern der flachen
#[derive(Default)]
pub struct Surface {
    parts: Vec<Part>,
    /// Flache Dreiecke
    flat: Vec<u32>,
    /// Aufsummierte Fläche bis einschließlich dieses Dreiecks
    area: Vec<f32>,
}
impl Surface {
    pub fn new(parts: Vec<(Arc<Vec<[Vec3; 3]>>, Mat4)>, max_slope: f32) -> Self {
        let min = max_slope.to_radians().cos();
        let mut s = Self::default();
        let mut first = 0;
        for (tris, at) in parts {
            let n = tris.len() as u32;
            s.parts.push(Part { tris, at, first });
            first += n;
        }
        let found: Vec<Vec<(u32, f32)>> = s.parts.par_iter().map(|p| p.flat(min)).collect();
        let count = found.iter().map(Vec::len).sum();
        (s.flat, s.area) = (Vec::with_capacity(count), Vec::with_capacity(count));
        let mut sum = 0.0;
        for (k, a) in found.into_iter().flatten() {
            sum += a;
            s.flat.push(k);
            s.area.push(sum);
        }
        s
    }
    /// Zufälliger Punkt und seine Normale
    pub(super) fn pick(&self, r: &mut Rng) -> Option<(Vec3, Vec3)> {
        let x = r.f() * self.area.last()?;
        let k = self.flat[self.area.partition_point(|a| *a < x).min(self.flat.len() - 1)];
        let p = &self.parts[self.parts.partition_point(|p| p.first <= k) - 1];
        let t = p.triangle((k - p.first) as usize);
        let (u, v) = (r.f().sqrt(), r.f());
        Some((
            t[0] * (1.0 - u) + t[1] * (u * (1.0 - v)) + t[2] * (u * v),
            (t[1] - t[0]).cross(t[2] - t[0]).normalize_or(Vec3::Y),
        ))
    }
}
impl Part {
    fn triangle(&self, k: usize) -> [Vec3; 3] {
        self.tris[k].map(|p| self.at.transform_point3(p))
    }
    /// Nummer und Fläche der Dreiecke, die flach genug liegen
    fn flat(&self, min: f32) -> Vec<(u32, f32)> {
        let one = |k: usize| {
            let t = self.triangle(k);
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            let a = n.length();
            (a > 1e-9 && n.y / a >= min).then_some((self.first + k as u32, a * 0.5))
        };
        (0..self.tris.len()).filter_map(one).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;

    /// Gezogen wird genau wie aus einer ausgeschriebenen Liste aller Dreiecke, auch über ein leeres Modell hinweg
    #[test]
    fn picks_like_a_plain_list() {
        let hill = |n: usize, h: f32| -> Arc<Vec<[Vec3; 3]>> {
            let p = |k: usize| Vec3::new((k % 7) as f32, h * ((k * k) % 5) as f32, (k / 7) as f32);
            Arc::new((0..n).map(|k| [p(k), p(k + 7), p(k + 1)]).collect())
        };
        let turned = |x: f32, a: f32, s: f32| {
            Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::from_rotation_x(a), Vec3::X * x)
        };
        let parts = vec![
            (hill(90, 0.1), turned(0.0, 0.2, 1.0)),
            (hill(0, 0.0), Mat4::IDENTITY),
            (hill(50, 0.3), turned(9.0, -0.4, 2.0)),
        ];
        let min = 40f32.to_radians().cos();
        let mut plain: Vec<([Vec3; 3], f32)> = vec![];
        for (tris, m) in &parts {
            for t in tris.iter() {
                let t = t.map(|p| m.transform_point3(p));
                let n = (t[1] - t[0]).cross(t[2] - t[0]);
                if n.length() > 1e-9 && n.y / n.length() >= min {
                    plain.push((t, plain.last().map_or(0.0, |l| l.1) + n.length() * 0.5));
                }
            }
        }
        let s = Surface::new(parts, 40.0);
        assert_eq!(s.flat.len(), plain.len());
        assert!(plain.len() > 20 && plain.len() < 140, "{} flat triangles", plain.len());
        let (mut a, mut b) = (Rng(7), Rng(7));
        for _ in 0..500 {
            let x = b.f() * plain.last().unwrap().1;
            let t = plain[plain.partition_point(|p| p.1 < x).min(plain.len() - 1)].0;
            let (u, v) = (b.f().sqrt(), b.f());
            let p = t[0] * (1.0 - u) + t[1] * (u * (1.0 - v)) + t[2] * (u * v);
            assert_eq!(s.pick(&mut a).unwrap().0, p);
        }
        assert!(Surface::default().pick(&mut a).is_none());
    }
}

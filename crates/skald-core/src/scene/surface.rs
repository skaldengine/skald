//! Oberflächen von Modellen, auf denen Bewuchs stehen kann.
use super::Rng;
use glam::{Mat4, Vec3};

/// Flächen von Modellen in der Welt, auf denen etwas stehen kann
#[derive(Default)]
pub struct Surface {
    tris: Vec<[Vec3; 3]>,
    /// Aufsummierte Fläche bis einschließlich dieses Dreiecks
    area: Vec<f32>,
}
impl Surface {
    pub fn add(&mut self, tris: &[[Vec3; 3]], m: Mat4, max_slope: f32) {
        let min = max_slope.to_radians().cos();
        for t in tris {
            let t = t.map(|p| m.transform_point3(p));
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            let a = n.length();
            if a > 1e-9 && n.y / a >= min {
                self.area.push(self.area.last().unwrap_or(&0.0) + a * 0.5);
                self.tris.push(t);
            }
        }
    }
    /// Zufälliger Punkt und seine Normale
    pub(super) fn pick(&self, r: &mut Rng) -> Option<(Vec3, Vec3)> {
        let x = r.f() * self.area.last()?;
        let t = self.tris[self.area.partition_point(|a| *a < x).min(self.tris.len() - 1)];
        let (u, v) = (r.f().sqrt(), r.f());
        Some((
            t[0] * (1.0 - u) + t[1] * (u * (1.0 - v)) + t[2] * (u * v),
            (t[1] - t[0]).cross(t[2] - t[0]).normalize_or(Vec3::Y),
        ))
    }
}

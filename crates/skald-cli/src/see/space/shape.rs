//! Die Oberfläche eines Modells auf der CPU: Strahlen treffen sie, Abstände lassen sich messen.
use super::bvh::{Bvh, enter};
use glam::{Vec2, Vec3};
use skald_asset::Mesh;
use std::cell::Cell;

/// Die Dreiecke, die auch die Strahlen des Renderers sehen: etwas vereinfacht
pub struct Shape {
    pub tris: Vec<[Vec3; 3]>,
    /// Material je Dreieck, Platz in `materials`
    pub mat: Vec<u16>,
    pub uv: Vec<[Vec2; 3]>,
    pub materials: Vec<String>,
    bvh: Bvh,
    /// So weit weicht sie vom gezeichneten Modell ab, in Metern
    pub error: f32,
    pub min: Vec3,
    pub max: Vec3,
    /// Laub und Halme aus Karten
    pub cards: bool,
}
impl Shape {
    pub fn new(m: &Mesh) -> Self {
        let many = if m.info.rt_far > 0 { m.info.rt_far as usize } else { m.rt_materials.len() };
        let v = |i: u32| &m.vertices[i as usize];
        let rows = || m.rt_indices.chunks_exact(3).take(many);
        let tris: Vec<[Vec3; 3]> = rows().map(|t| [0, 1, 2].map(|k| Vec3::from(v(t[k]).pos))).collect();
        let boxes: Vec<_> = tris.iter().map(|[a, b, c]| (a.min(*b).min(*c), a.max(*b).max(*c))).collect();
        let (min, max) = boxes.iter().fold((Vec3::MAX, Vec3::MIN), |s, b| (s.0.min(b.0), s.1.max(b.1)));
        Self {
            uv: rows().map(|t| [0, 1, 2].map(|k| Vec2::from(v(t[k]).uv))).collect(),
            mat: m.rt_materials.iter().take(many).map(|k| *k as u16).collect(),
            materials: m.info.materials.clone(),
            bvh: Bvh::new(&boxes),
            tris,
            error: m.info.rt_error,
            min,
            max,
            cards: m.info.cards,
        }
    }
    /// Nächster Treffer in Vielfachen von `d`, dazu das Dreieck
    pub fn ray(&self, o: Vec3, d: Vec3, max: f32) -> Option<(f32, u32)> {
        let (best, tri) = (Cell::new(max), Cell::new(None));
        let back = d.recip();
        self.bvh.visit(
            |lo, hi| enter(o, back, best.get(), lo, hi),
            |i| {
                if let Some(t) = hit(o, d, &self.tris[i as usize]).filter(|t| *t < best.get()) {
                    best.set(t);
                    tri.set(Some(i));
                }
            },
        );
        tri.get().map(|i| (best.get(), i))
    }
    /// Wie oft ein Strahl die Oberfläche durchstößt. Ungerade heißt: Er beginnt innen, falls sie geschlossen ist
    pub fn crossings(&self, o: Vec3, d: Vec3) -> u32 {
        let (n, back) = (Cell::new(0), d.recip());
        self.bvh.visit(
            |lo, hi| enter(o, back, f32::MAX, lo, hi),
            |i| n.set(n.get() + hit(o, d, &self.tris[i as usize]).is_some() as u32),
        );
        n.get()
    }
    /// Abstand zur Oberfläche, falls er kleiner als `max` ist
    pub fn distance(&self, p: Vec3, max: f32) -> Option<f32> {
        let best = Cell::new(max * max);
        self.bvh.visit(
            |lo, hi| Some(p.distance_squared(p.clamp(lo, hi))).filter(|d| *d < best.get()),
            |i| best.set(best.get().min(p.distance_squared(nearest(p, &self.tris[i as usize])))),
        );
        (best.get() < max * max).then(|| best.get().sqrt())
    }
}
/// Möller–Trumbore, beide Seiten zählen
fn hit(o: Vec3, d: Vec3, [a, b, c]: &[Vec3; 3]) -> Option<f32> {
    let (e, f) = (*b - *a, *c - *a);
    let p = d.cross(f);
    let det = e.dot(p);
    if det == 0.0 {
        return None;
    }
    let s = o - *a;
    let u = s.dot(p) / det;
    let q = s.cross(e);
    let v = d.dot(q) / det;
    let t = f.dot(q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0).then_some(t)
}
/// Nächster Punkt eines Dreiecks (Ericson, Real-Time Collision Detection)
fn nearest(p: Vec3, [a, b, c]: &[Vec3; 3]) -> Vec3 {
    let (ab, ac, ap) = (*b - *a, *c - *a, p - *a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return *a;
    }
    let bp = p - *b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return *b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return *a + ab * (d1 / (d1 - d3));
    }
    let cp = p - *c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return *c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return *a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return *b + (*c - *b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let k = 1.0 / (va + vb + vc);
    *a + ab * (vb * k) + ac * (vc * k)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    /// Würfel mit halber Kante `h`
    pub fn cube(h: f32) -> Shape {
        let p = |i: usize| Vec3::new([-h, h][i & 1], [-h, h][i >> 1 & 1], [-h, h][i >> 2]);
        let f = [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]];
        let tris: Vec<_> = f.iter().flat_map(|[a, b, c, d]| [[p(*a), p(*b), p(*c)], [p(*a), p(*c), p(*d)]]).collect();
        let boxes: Vec<_> = tris.iter().map(|[a, b, c]| (a.min(*b).min(*c), a.max(*b).max(*c))).collect();
        Shape {
            mat: vec![0; tris.len()],
            uv: vec![[Vec2::ZERO; 3]; tris.len()],
            materials: vec!["m".into()],
            bvh: Bvh::new(&boxes),
            tris,
            error: 0.0,
            min: Vec3::splat(-h),
            max: Vec3::splat(h),
            cards: false,
        }
    }
    #[test]
    fn rays_and_distances() {
        let c = cube(1.0);
        assert!((c.ray(Vec3::new(5.0, 0.2, 0.3), -Vec3::X, 9.0).unwrap().0 - 4.0).abs() < 1e-5);
        assert!(c.ray(Vec3::new(5.0, 1.2, 0.3), -Vec3::X, 9.0).is_none());
        let way = Vec3::new(0.31, 0.92, 0.17);
        assert_eq!((c.crossings(Vec3::splat(0.1), way), c.crossings(Vec3::new(0.0, -3.0, 0.0), way) % 2), (1, 0));
        assert!((c.distance(Vec3::new(2.0, 2.0, 0.0), 3.0).unwrap() - 2f32.sqrt()).abs() < 1e-5);
        assert!(c.distance(Vec3::new(3.0, 0.0, 0.0), 1.5).is_none());
    }
}

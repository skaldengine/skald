//! Senkrecht durch die festen Körper: Wo ist an dieser Stelle Stein, wo Luft?
use super::{Phys, Stone, Tag, layer::group, v};
use glam::{Vec2, Vec3};
use rapier3d::{
    parry::{
        bounding_volume::Aabb,
        query::Ray,
        shape::{Shape, Triangle},
    },
    prelude::*,
};

impl Phys {
    /// Volle Abschnitte (unten, oben) zwischen `bottom` und `top`, ungeordnet. Lose Teile zählen nicht.
    pub fn column(&self, p: Vec2, bottom: f32, top: f32) -> Vec<(f32, f32)> {
        self.layers(p, bottom, top).into_iter().map(|l| (l.1, l.2)).collect()
    }
    /// Dieselben, dazu, zu wem sie gehören
    pub(super) fn layers(&self, p: Vec2, bottom: f32, top: f32) -> Vec<(Tag, f32, f32)> {
        let f = QueryFilter::only_fixed().groups(group(Group::GROUP_3, Group::GROUP_1));
        let q = self.w.query_pipeline_with_filter(f);
        let line = Aabb::new(v(Vec3::new(p.x, bottom, p.y)), v(Vec3::new(p.x, top, p.y)));
        let (mut out, mut one) = (vec![], vec![]);
        for (_, c) in q.intersect_aabb_conservative(line) {
            let (at, tag) = (c.position(), Tag::of(c.user_data));
            if let Some(m) = c.shape().as_trimesh() {
                shell(m, |k| m.triangle(k), at, p, bottom, top, &mut one);
            } else if let Some(m) = Stone::of(c.shape()) {
                shell(m, |k| m.triangle(k), at, p, bottom, top, &mut one);
            }
            if c.shape().as_trimesh().is_some() || Stone::of(c.shape()).is_some() {
                out.extend(one.drain(..).map(|(low, high)| (tag, low, high)));
                continue;
            }
            let cast = |y: f32, d: f32| {
                let ray = Ray::new(v(Vec3::new(p.x, y, p.y)), v(Vec3::Y * d));
                c.shape().cast_ray(at, &ray, top - bottom, true)
            };
            if let (Some(a), Some(b)) = (cast(top, -1.0), cast(bottom, 1.0)) {
                out.push((tag, bottom + b, top - a));
            }
        }
        out
    }
}
/// Netz aus Dreiecken: Nach oben gewandte Flächen beginnen einen vollen Abschnitt, nach unten gewandte beenden ihn.
/// Fehlt die Unterseite, ist darunter alles voll.
fn shell(
    m: &dyn Shape,
    triangle: impl Fn(u32) -> Triangle,
    at: &Pose,
    p: Vec2,
    bottom: f32,
    top: f32,
    out: &mut Vec<(f32, f32)>,
) {
    let ray = |y: f32| Ray::new(v(Vec3::new(p.x, y, p.y)), v(Vec3::NEG_Y));
    let (mut y, mut roof, mut depth) = (top, None, 0);
    for _ in 0..24 {
        let Some(hit) = m.cast_ray_and_get_normal(at, &ray(y), y - bottom, false) else { break };
        let here = y - hit.time_of_impact;
        let up = (at.rotation * triangle(hit.subshape).scaled_normal()).y > 0.0;
        if up {
            roof.get_or_insert(here);
            depth += 1;
        } else {
            // Von unten hineingeraten: Bis oben war es voll
            let from = *roof.get_or_insert(top);
            depth -= 1;
            if depth <= 0 {
                out.push((here, from));
                (roof, depth) = (None, 0);
            }
        }
        y = here - 1e-3;
    }
    if let Some(r) = roof {
        out.push((f32::MIN, r));
    }
}

#[cfg(test)]
mod tests {
    use crate::{phys::Phys, phys::tests::boxed, scene::ColliderDesc};
    use glam::{Quat, Vec2, Vec3};
    fn cube(lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
        let c = |i: usize| Vec3::new([lo.x, hi.x][i & 1], [lo.y, hi.y][i >> 1 & 1], [lo.z, hi.z][i >> 2 & 1]);
        let f = [[2, 6, 7, 3], [0, 1, 5, 4], [0, 4, 6, 2], [1, 3, 7, 5], [0, 2, 3, 1], [4, 5, 7, 6]];
        f.iter().flat_map(|q| [[c(q[0]), c(q[1]), c(q[2])], [c(q[0]), c(q[2]), c(q[3])]]).collect()
    }
    #[test]
    fn boxes_and_meshes_have_a_top_and_a_bottom() {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::new(0.0, 3.0, 0.0), Vec3::new(1.0, 0.5, 1.0));
        let mut t = cube(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        t.extend(cube(Vec3::new(-1.0, 5.0, -1.0), Vec3::new(1.0, 6.0, 1.0)));
        p.add_mesh("m", &t).unwrap();
        let d = ColliderDesc { shape: "mesh".into(), size: vec![], offset: Vec3::ZERO, ..Default::default() };
        p.fixed(2, &d, "m", Vec3::ZERO, Quat::IDENTITY, Vec3::ONE).unwrap();
        p.step(0.016, |_, _, _| {});
        let mut c = p.column(Vec2::new(0.3, 0.2), -5.0, 9.0);
        c.sort_by(|a, b| a.0.total_cmp(&b.0));
        let want = [(0.0, 1.0), (2.5, 3.5), (5.0, 6.0)];
        assert_eq!(c.len(), 3, "{c:?}");
        assert!(c.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3), "{c:?}");
        assert!(p.column(Vec2::new(3.0, 0.0), -5.0, 9.0).is_empty());
    }
}

//! Wo Stoff an festen und losen Körpern anliegt.
use super::{Phys, g, layer::*, v};
use crate::soft::Wall;
use glam::Vec3;
use rapier3d::{parry::bounding_volume::BoundingVolume, prelude::*};

impl Phys {
    /// Für jeden Punkt die nächste Fläche, die er in `dt` erreichen könnte
    pub fn walls(&self, p: &[Vec3], vel: &[Vec3], (lo, hi): (Vec3, Vec3), own: u32, dt: f32) -> Vec<Wall> {
        let area = Aabb::new(v(lo), v(hi)).loosened(0.15);
        let f = QueryFilter::default().groups(group(FEEL, FIXED | LOOSE | CAR));
        let q = self.w.query_pipeline_with_filter(f);
        // Die Reihenfolge aus dem Suchbaum ist nicht verlässlich, die der Nummern schon
        let mut near: Vec<_> = q.intersect_aabb_conservative(area).filter(|(_, c)| c.user_data as u32 != own).collect();
        near.sort_by_key(|(h, _)| h.into_raw_parts());
        near.truncate(24);
        let boxes: Vec<Aabb> = near.iter().map(|(_, c)| c.compute_aabb()).collect();
        let mut out = vec![];
        for (k, (p, w)) in (0u32..).zip(p.iter().zip(vel)) {
            let reach = 0.03 + w.length() * dt * 1.5;
            for ((_, c), b) in near.iter().zip(&boxes) {
                if !b.loosened(reach).contains_local_point(v(*p)) {
                    continue;
                }
                let hit = c.shape().project_point(c.position(), v(*p), false);
                let d = *p - g(hit.point);
                if !hit.is_inside && d.length() > reach {
                    continue;
                }
                let normal = if hit.is_inside { -d } else { d }.normalize_or(Vec3::Y);
                let body = c.parent().and_then(|h| self.w.bodies.get(h));
                let vel = body.map_or(Vec3::ZERO, |b| g(b.velocity_at_point(v(*p))));
                out.push(Wall { knot: k, at: g(hit.point), normal, vel });
            }
        }
        out
    }
}

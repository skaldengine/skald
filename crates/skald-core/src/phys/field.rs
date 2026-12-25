use super::{Phys, g, sane::sound, v, wing::WINGS};
use crate::world::Blast;
use glam::Vec3;
use rapier3d::prelude::*;

fn area(b: &RigidBody, colliders: &ColliderSet) -> f32 {
    b.colliders().iter().filter_map(|c| colliders.get(*c)).fold(0.0, |a, c| {
        let e = g(c.shape().compute_local_aabb().extents());
        a + (e.x * e.y).max(e.y * e.z).max(e.x * e.z)
    })
}

impl Phys {
    pub fn sway(&mut self, f: impl Fn(Vec3, Vec3, &dyn Fn() -> f32) -> Vec3) {
        let PhysicsWorld { bodies, colliders, .. } = &mut self.w;
        let mut hit = vec![];
        for (h, b) in bodies.iter().filter(|b| b.1.is_dynamic()) {
            let vel = g(b.linvel());
            let area = || if b.user_data & WINGS == 0 { area(b, colliders) / b.mass().max(1e-3) } else { 0.0 };
            let dv = f(g(b.center_of_mass()), vel, &area);
            if dv.is_finite() && dv.length_squared() > 1e-7 && (!b.is_sleeping() || dv.length() > 0.02) {
                hit.push((h, vel + dv));
            }
        }
        for (h, vel) in hit {
            if let Some(b) = bodies.get_mut(h) {
                b.set_linvel(v(vel), true);
            }
        }
    }
    pub fn kick(&mut self, id: u32, j: Vec3, at: Option<Vec3>) {
        if !sound("a kick or force on", id, &[j, at.unwrap_or_default()]) {
            return;
        }
        if let Some(m) = self.flesh_mass(id) {
            let near = |p: Vec3| at.map_or(1.0, |a| 3.0 * (-(p.distance_squared(a)) / 0.09).exp());
            return self.shove_flesh(id, |p| j / m * near(p));
        }
        let Some(h) = self.bodies.get(&id).copied() else { return };
        self.free_far(h);
        if let Some(b) = self.w.bodies.get_mut(h) {
            let at = at.map_or(b.center_of_mass(), v);
            b.apply_impulse_at_point(v(j), at, true);
        }
    }
    pub fn blast(&mut self, w: &Blast) {
        let (PhysicsWorld { bodies, colliders, .. }, still) = (&mut self.w, &mut self.still);
        for (h, b) in bodies.iter_mut().filter(|b| b.1.is_dynamic()) {
            let at = g(b.center_of_mass());
            let (p, dir) = w.at(at);
            if p <= 0.0 {
                continue;
            }
            if let Some(s) = still.remove(&h.into_raw_parts()) {
                s.free(b);
            }
            let dv = (p * area(b, colliders).min(2.0) / b.mass().max(1e-3)).min(45.0);
            let off = Vec3::new((at.z * 7.3).sin(), (at.x * 5.1).cos(), (at.y * 9.7).sin());
            b.set_linvel(v(g(b.linvel()) + dir * dv), true);
            b.set_angvel(v(g(b.angvel()) + dir.cross(off) * dv.min(12.0) * 0.6), true);
        }
    }
}

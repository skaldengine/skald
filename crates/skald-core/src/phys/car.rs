mod trip;
pub use trip::Trip;

use super::{Phys, Tag, V, g, layer::*, pose, v};
use anyhow::{Context, Result};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;
use skald_drive::{CarDesc, track::walls::Block};

#[derive(Clone, Copy, Debug)]
pub struct Crash {
    pub with: u32,
    pub pos: Vec3,
    pub normal: Vec3,
    pub impulse: f32,
}

fn corners(d: &CarDesc) -> Vec<V> {
    let [l, w, h] = d.size;
    let (l, w) = (l * 0.5, w * 0.5);
    let low = d.clearance + 0.1;
    let belt = low + (h - low) * 0.55;
    let nose = d.belts.as_ref().map_or(low + 0.12, |b| b.front.at[1].min(b.rear.at[1]).min(belt * 0.9).max(low + 0.12));
    let foot = if d.belts.is_some() { d.wheelbase / l.max(0.1) } else { 0.86 };
    let mut out = vec![];
    for x in [-1.0, 1.0] {
        for (px, y, z) in [
            (0.88, low, -l * foot),
            (0.88, low, l * foot),
            (0.98, nose, -l * 0.72),
            (0.98, nose, l * 0.78),
            (0.72, nose, -l),
            (0.76, nose, l),
            (1.0, belt, -l * 0.7),
            (1.0, belt, l * 0.76),
            (0.76, belt * 0.96, -l * 0.98),
            (0.8, belt, l * 0.99),
            (0.7, h, -l * 0.12),
            (0.7, h, l * 0.4),
        ] {
            out.push(V::new(x * px * w, y, z));
        }
    }
    out
}

pub(super) fn car_group() -> InteractionGroups {
    group(CAR, Group::ALL ^ SOIL)
}
fn mass(d: &CarDesc) -> MassProperties {
    MassProperties::new(v(d.middle()), d.mass, v(d.turning()))
}
fn kit(d: &CarDesc, hull: ColliderBuilder, p: Vec3, q: Quat) -> (RigidBodyBuilder, ColliderBuilder) {
    let body = RigidBodyBuilder::dynamic()
        .pose(pose(p, q))
        .gravity_scale(0.0)
        .linear_damping(0.0)
        .angular_damping(0.0)
        .ccd_enabled(true)
        .can_sleep(false)
        .additional_mass_properties(mass(d));
    (body, hull.density(0.0).friction(0.22).restitution(0.12).collision_groups(car_group()))
}
fn crashes(w: &PhysicsWorld, h: RigidBodyHandle) -> Vec<Crash> {
    let mut out: Vec<Crash> = vec![];
    let Some(b) = w.bodies.get(h) else { return out };
    for c in b.colliders() {
        for p in w.narrow_phase.contact_pairs_with(*c) {
            let other = if p.collider1 == *c { p.collider2 } else { p.collider1 };
            let sign = if p.collider1 == *c { -1.0 } else { 1.0 };
            let Some(m) = p.manifolds().iter().max_by(|a, b| force(a).total_cmp(&force(b))) else { continue };
            let hard = m.points.iter().max_by(|a, b| a.data.impulse.total_cmp(&b.data.impulse));
            let (Some(q), Some(first)) = (hard, w.colliders.get(p.collider1)) else { continue };
            let place = m.subshape_pos1().map_or(*first.position(), |s| first.position() * s);
            let at = place * q.local_p1;
            let impulse: f32 = p.manifolds().iter().map(force).sum();
            let with = w.colliders.get(other).map_or(0, |c| c.user_data as u32);
            if impulse > 0.0 {
                out.push(Crash { with, pos: g(at), normal: g(m.data.normal) * sign, impulse });
            }
        }
    }
    out.sort_by(|a, b| b.impulse.total_cmp(&a.impulse));
    out.dedup_by_key(|c| c.with);
    out
}

impl Phys {
    pub fn car(&mut self, id: u32, d: &CarDesc, p: Vec3, q: Quat) -> Result<()> {
        let shape = ColliderBuilder::convex_hull(&corners(d)).context("size of the car must be larger than 0")?;
        let kind = self.rules.kind("car");
        let (body, shape) = kit(d, shape, p, q);
        let shape = shape.user_data(Tag::new(id, 0, kind).pack()).active_events(ActiveEvents::COLLISION_EVENTS);
        let (h, _) = self.w.insert(body.user_data(id as u128), shape);
        self.bodies.insert(id, h);
        Ok(())
    }
    pub fn car_weigh(&mut self, id: u32, d: &CarDesc) {
        if let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get_mut(*h)) {
            b.set_additional_mass_properties(mass(d), true);
        }
    }
    pub fn car_send(&mut self, id: u32, p: Vec3, q: Quat, vel: Vec3, spin: Vec3) {
        if let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get_mut(*h)) {
            b.set_position(pose(p, q), true);
            b.set_linvel(v(vel), true);
            b.set_angvel(v(spin), true);
        }
    }
    pub fn crashes(&self, id: u32) -> Vec<Crash> {
        self.bodies.get(&id).map_or_else(Vec::new, |h| crashes(&self.w, *h))
    }
    pub fn let_cars_over(&mut self, id: u32, most: f32) {
        let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get(*h)) else { return };
        if !b.is_dynamic() || b.mass() > most {
            return;
        }
        for h in b.colliders().to_vec() {
            if let Some(c) = self.w.colliders.get_mut(h) {
                let g = c.collision_groups();
                c.set_collision_groups(group(g.memberships, g.filter.difference(CAR)));
            }
        }
    }
    pub fn road(&mut self, id: u32, model: &str) -> Result<()> {
        let mesh = self.meshes.get(model).and_then(|m| m.tri()).context("the road has no triangles")?.clone();
        let c = ColliderBuilder::new(SharedShape::new(mesh))
            .user_data(id as u128)
            .friction(0.9)
            .collision_groups(group(FIXED, Group::ALL ^ CAR));
        self.fixed.insert(id, self.w.insert_collider(c, None));
        Ok(())
    }
    pub fn road_walls(&mut self, id: u32, all: &[Block]) {
        for b in all {
            let c = ColliderBuilder::cuboid(b.half.x, b.half.y, b.half.z)
                .position(pose(b.pos, b.rot))
                .user_data(id as u128)
                .friction(0.25)
                .collision_groups(group(BARRIER, CAR));
            self.w.insert_collider(c, None);
        }
    }
    pub fn solid_in(&self, lo: Vec3, hi: Vec3) -> bool {
        let f = QueryFilter::only_fixed().groups(group(CAR, FIXED));
        let q = self.w.query_pipeline_with_filter(f);
        let near = q.intersect_aabb_conservative(rapier3d::parry::bounding_volume::Aabb::new(v(lo), v(hi)));
        near.into_iter().next().is_some()
    }
    pub fn wheel_ray(&self, from: Vec3, dir: Vec3, max: f32) -> Option<(f32, Vec3, u32)> {
        let f = QueryFilter::only_fixed().groups(group(CAR, FIXED));
        let ray = rapier3d::parry::query::Ray::new(v(from), v(dir));
        let (c, hit) = self.w.query_pipeline_with_filter(f).cast_ray_and_get_normal(&ray, max, true)?;
        let n = g(hit.normal);
        let n = if n.dot(dir) > 0.0 { -n } else { n };
        (hit.time_of_impact > 1e-4).then(|| (hit.time_of_impact, n, self.w.colliders[c].user_data as u32))
    }
}
fn force(m: &ContactManifold) -> f32 {
    m.points.iter().map(|p| p.data.impulse).sum()
}
pub fn spin_between(a: Quat, b: Quat, dt: f32) -> Vec3 {
    let d = (b * a.inverse()).normalize();
    let d = if d.w < 0.0 { -d } else { d };
    d.to_scaled_axis() / dt
}

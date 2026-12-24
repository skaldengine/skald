//! Figuren und lose Teile: Der Leib stößt Leichtes weg, stemmt sich gegen Schweres und lastet auf dem, worauf er steht.
use super::{Build, Phys, Tag, g, layer::*, pose, v};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;
use std::collections::BTreeSet;

/// Etwas Schweres hat eine Figur getroffen
#[derive(Clone, Copy, Debug)]
pub struct Bump {
    pub by: u32,
    pub pos: Vec3,
    pub dir: Vec3,
    pub speed: f32,
    /// Ns
    pub impulse: f32,
}

impl Phys {
    /// Gibt es etwas, das Figuren anstoßen könnten?
    pub fn lively(&self) -> bool {
        !self.bodies.is_empty() || self.others > 0
    }
    /// Leib einer Figur nachführen, damit lose Teile an ihm abprallen. `fresh`: ohne Schwung dorthin
    pub fn body_of(&mut self, b: &Build, feet: Vec3, fresh: bool) {
        if !feet.is_finite() {
            return;
        }
        let at = pose(feet + Vec3::Y * b.height * 0.5, Quat::IDENTITY);
        if let Some(r) = self.men.get(&b.id).and_then(|h| self.w.bodies.get_mut(*h)) {
            if fresh {
                r.set_position(at, true)
            } else {
                r.set_next_kinematic_position(at)
            }
            return;
        }
        let r = b.radius * 0.9;
        let shape = ColliderBuilder::capsule_y((b.height * 0.5 - r).max(0.02), r)
            .friction(0.4)
            .user_data(Tag::new(b.id, 0, FLESH).pack())
            .collision_groups(group(MAN, LIGHT | SCRAP | LIMB));
        let (h, _) = self.w.insert(RigidBodyBuilder::kinematic_position_based().pose(at), shape);
        self.men.insert(b.id, h);
    }
    /// Leiber von Figuren entfernen, die nicht in `keep` stehen
    pub fn keep_bodies(&mut self, keep: &BTreeSet<u32>) {
        for id in self.men.keys().filter(|k| !keep.contains(k)).copied().collect::<Vec<_>>() {
            self.w.remove_body(self.men.remove(&id).unwrap());
        }
    }
    fn body_at(&mut self, c: ColliderHandle) -> Option<&mut RigidBody> {
        let h = self.w.colliders.get(c)?.parent()?;
        self.w.bodies.get_mut(h).filter(|b| b.is_dynamic())
    }
    /// Gegen etwas Schweres stemmen: höchstens `force` N, und nie schneller als die Figur selbst gehen will
    pub fn heave(&mut self, b: &Build, feet: Vec3, want: Vec3, force: f32, dt: f32) {
        let dir = want.normalize_or_zero();
        let Some((_, n, c)) = self.sweep(b, feet, dir * 0.08) else { return };
        let Some(body) = self.body_at(c) else { return };
        let at = feet + Vec3::Y * b.height * 0.55 + dir * b.radius;
        let push = Vec3::new(-n.x, 0.0, -n.z).normalize_or(dir);
        let slow = (want.dot(push) - g(body.velocity_at_point(v(at))).dot(push)).max(0.0);
        let j = (slow * body.mass()).min(force * dt * dir.dot(push).max(0.0));
        body.apply_impulse_at_point(v(push * j), v(at), true);
    }
    /// Gewicht einer Figur auf dem Körper, auf dem sie steht
    pub fn burden(&mut self, id: u32, feet: Vec3, impulse: Vec3) {
        if let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get_mut(*h)) {
            b.apply_impulse_at_point(v(impulse), v(feet), !b.is_sleeping() || impulse.length() > b.mass() * 0.1);
        }
    }
    /// Der heftigste Stoß eines schweren losen Teils gegen eine Figur, die sich mit `vel` bewegt
    pub fn bump(&self, b: &Build, feet: Vec3, vel: Vec3, weight: f32) -> Option<Bump> {
        let f = QueryFilter::only_dynamic().groups(group(FEEL, FIRM));
        let q = self.w.query_pipeline_with_filter(f);
        let mid = feet + Vec3::Y * b.height * 0.5;
        let shape = Capsule::new_y((b.height * 0.5 - b.radius).max(0.02), b.radius + 0.06);
        let mut worst: Option<Bump> = None;
        for (_, c) in q.intersect_shape(pose(mid, Quat::IDENTITY), &shape) {
            let Some(r) = c.parent().and_then(|h| self.w.bodies.get(h)) else { continue };
            let near = g(c.shape().project_point(c.position(), v(mid), true).point);
            let dir = Vec3::new(mid.x - near.x, (mid.y - near.y) * 0.3, mid.z - near.z).normalize_or(Vec3::Y);
            let speed = (g(r.velocity_at_point(v(near))) - vel).dot(dir);
            let impulse = speed * r.mass() * weight / (r.mass() + weight);
            if speed > 1.0 && worst.is_none_or(|w| w.impulse < impulse) {
                worst = Some(Bump { by: c.user_data as u32, pos: near, dir, speed, impulse });
            }
        }
        worst
    }
    /// Festgehaltenes nachziehen: so schnell zur Hand, wie `force` es erlaubt
    pub fn carry(&mut self, id: u32, to: Vec3, turn: Quat, force: f32, dt: f32) -> f32 {
        let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get_mut(*h)) else { return f32::MAX };
        let away = to - g(b.translation());
        let r = b.rotation();
        let mut q = turn * Quat::from_xyzw(r.x, r.y, r.z, r.w).inverse();
        q = if q.w < 0.0 { -q } else { q };
        let most = force * dt / b.mass().max(0.1);
        let (now, want) = (g(b.linvel()), (away / dt * 0.35).clamp_length_max(12.0));
        b.set_linvel(v(now + (want - now).clamp_length_max(most) - self.rules.gravity * dt), true);
        b.set_angvel(v((q.to_scaled_axis() / dt * 0.3).clamp_length_max(14.0)), true);
        away.length()
    }
    /// Getragenes stößt nicht gegen seinen Träger
    pub fn held(&mut self, id: u32, on: bool) {
        let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get(*h)) else { return };
        for c in b.colliders().to_vec() {
            if let Some(c) = self.w.colliders.get_mut(c) {
                let mut g = c.collision_groups();
                g.filter.set(MAN | FEEL, !on);
                c.set_collision_groups(g);
            }
        }
    }
}

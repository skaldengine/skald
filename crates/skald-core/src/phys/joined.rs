use super::{Phys, car::car_group, g, layer::*, pose, sane::*, shape, v};
use crate::scene::ColliderDesc;
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;
use std::collections::BTreeMap;

const NEAR: f32 = 1e-4;
const STRAIGHT: f32 = 1e-6;

pub type Form = SharedShape;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    Out,
    Own,
    With(u32),
}
#[derive(Clone, Copy)]
struct Part {
    host: u32,
    shape: ColliderHandle,
}
#[derive(Clone, Copy)]
struct Bare {
    mass: f32,
    center: Option<Vec3>,
    base: Group,
}
#[derive(Clone, Default)]
pub(super) struct Joined {
    parts: BTreeMap<u32, Part>,
    bare: BTreeMap<u32, Bare>,
}

impl Joined {
    pub fn is_bare(&self, id: u32) -> bool {
        self.bare.contains_key(&id)
    }
}

fn rest((p, q): (Vec3, Quat), d: &ColliderDesc, scale: Vec3) -> Pose {
    pose(p + q * (d.offset * scale), q)
}
fn is_near(a: &Pose, b: &Pose) -> bool {
    let (p, q) = (a.rotation, b.rotation);
    let same = (p.x * q.x + p.y * q.y + p.z * q.z + p.w * q.w).abs();
    g(a.translation).abs_diff_eq(g(b.translation), NEAR) && 1.0 - same < STRAIGHT
}

impl Phys {
    pub fn seat(&self, id: u32) -> Seat {
        match self.joined.parts.get(&id) {
            Some(p) => Seat::With(p.host),
            None if self.bodies.contains_key(&id) || self.fixed.contains_key(&id) => Seat::Own,
            None => Seat::Out,
        }
    }
    pub fn core(&self, id: u32) -> u32 {
        self.joined.parts.get(&id).map_or(id, |p| p.host)
    }
    pub(super) fn trunk(&self, id: u32) -> Option<RigidBodyHandle> {
        self.bodies.get(&self.core(id)).copied()
    }
    pub fn is_loose(&self, id: u32) -> bool {
        self.bodies.contains_key(&id)
    }
    pub(super) fn face(&self, id: u32) -> Option<ColliderHandle> {
        self.joined.parts.get(&id).map(|p| p.shape).or_else(|| self.fixed.get(&id).copied())
    }
    pub fn form(&self, id: u32) -> Option<Form> {
        Some(self.w.colliders.get(self.face(id)?)?.shared_shape().clone())
    }
    pub fn bare(&mut self, id: u32, d: &ColliderDesc, p: Vec3, q: Quat, scale: Vec3, mass: f32) -> Result<()> {
        if self.bodies.contains_key(&id) {
            return Ok(());
        }
        let body = super::nature::body(RigidBodyBuilder::dynamic(), d)?;
        let body = body.ccd_enabled(d.fast).pose(pose(p, q)).user_data(id as u128);
        self.bodies.insert(id, self.w.insert_body(body));
        let center = d.center.map(|c| c * scale);
        self.joined.bare.insert(id, Bare { mass, center, base: super::loose::class(d, mass) });
        Ok(())
    }
    pub fn may_join(&self, d: &ColliderDesc, model: &str, grown: Option<Vec3>) -> Result<()> {
        ensure!(
            d.shape != "mesh",
            "a collider below a body cannot have the shape 'mesh', give it a hull, box, sphere, capsule or cylinder"
        );
        grown.map_or(Ok(()), |size| shape::builder(d, size, self.meshes.get(model)).map(|_| ()))
    }
    #[allow(clippy::too_many_arguments)]
    pub fn join_shape(
        &mut self,
        id: u32,
        host: u32,
        d: &ColliderDesc,
        model: &str,
        at: (Vec3, Quat),
        scale: Vec3,
        form: Option<Form>,
    ) -> Result<()> {
        self.may_join(d, model, None)?;
        let Some(h) = self.bodies.get(&host).copied() else { return Ok(()) };
        let form = match form {
            Some(f) => f,
            None => match shape::builder(d, scale, self.meshes.get(model))? {
                Some(b) => b.shape,
                None => return Ok(()),
            },
        };
        let base = self.base_of(host, h);
        let b = ColliderBuilder::new(form).density(0.0).position(rest(at, d, scale));
        let b = self.dress(b, d, id, base)?.active_events(ActiveEvents::COLLISION_EVENTS);
        let b = if base == CAR && d.layer.is_empty() { b.collision_groups(car_group()) } else { b };
        let b = if self.apart.names(host) { b.active_hooks(ActiveHooks::FILTER_CONTACT_PAIRS) } else { b };
        let shape = self.w.insert_collider(b, Some(h));
        self.joined.parts.insert(id, Part { host, shape });
        self.apart.belts.remove(&id);
        self.set_belt(id, d.belt);
        self.changed(host);
        Ok(())
    }
    pub fn fit_shape(&mut self, id: u32, d: &ColliderDesc, model: &str, at: (Vec3, Quat), scale: Vec3, same: bool) {
        if !sound("a new place or size of", id, &[at.0, scale]) || !sound_turn(at.1) {
            return;
        }
        let Some(part) = self.joined.parts.get(&id).copied() else { return };
        let form = match same {
            true => None,
            false => shape::builder(d, scale, self.meshes.get(model)).ok().flatten().map(|b| b.shape),
        };
        let to = rest(at, d, scale);
        let Some(now) = self.w.colliders.get(part.shape) else { return };
        if form.is_none() && now.position_wrt_parent().is_some_and(|p| is_near(p, &to)) {
            return;
        }
        if let Some(c) = self.w.colliders.get_mut(part.shape) {
            if let Some(f) = form {
                c.set_shape(f);
            }
            c.set_position_wrt_parent(to);
        }
        self.changed(part.host);
    }
    pub(super) fn leave(&mut self, id: u32) {
        self.joined.bare.remove(&id);
        if self.joined.parts.is_empty() {
            return;
        }
        let Some(part) = self.joined.parts.remove(&id) else {
            self.joined.parts.retain(|_, p| p.host != id);
            return;
        };
        self.w.remove_collider(part.shape);
        let Some(h) = self.bodies.get(&part.host).copied().filter(|_| self.joined.is_bare(part.host)) else { return };
        if self.w.bodies.get(h).is_none_or(|b| b.colliders().is_empty()) {
            self.rest_joints(|id| id == part.host);
            self.w.remove_body(h);
            self.bodies.remove(&part.host);
            self.hulls.remove(&part.host);
            self.joined.bare.remove(&part.host);
        } else {
            self.changed(part.host);
        }
    }
    pub(super) fn reweigh(&mut self, id: u32, d: &ColliderDesc, scale: Vec3) -> bool {
        let Some(bare) = self.joined.bare.get_mut(&id) else { return false };
        bare.center = d.center.map(|c| c * scale);
        self.changed(id);
        true
    }
    fn base_of(&self, host: u32, h: RigidBodyHandle) -> Group {
        if let Some(b) = self.joined.bare.get(&host) {
            return b.base;
        }
        let first = self.w.bodies.get(h).and_then(|b| b.colliders().first()).and_then(|c| self.w.colliders.get(*c));
        let own = first.map_or(LIGHT, |c| c.collision_groups().memberships & (LOOSE | CAR));
        if own.is_empty() { LIGHT } else { own }
    }
    fn changed(&mut self, host: u32) {
        let Some(h) = self.bodies.get(&host).copied() else { return };
        self.free_far(h);
        let bare = self.joined.bare.get(&host).copied();
        let PhysicsWorld { bodies, colliders, .. } = &mut self.w;
        let Some(b) = bodies.get_mut(h) else { return };
        b.wake_up(true);
        let Some(bare) = bare else { return };
        self.hulls.remove(&host);
        let of = |c: &ColliderHandle| {
            let c = colliders.get(*c)?;
            Some(c.shape().mass_properties(1.0).transform_by(c.position_wrt_parent()?))
        };
        let Some(mut all) = b.colliders().iter().filter_map(of).reduce(|a, b| a + b) else { return };
        all.set_mass(bare.mass, true);
        if let Some(c) = bare.center {
            all.local_com = v(c);
        }
        b.set_additional_mass_properties(all, true);
        b.recompute_mass_properties_from_colliders(colliders);
    }
}

#[cfg(test)]
mod tests;

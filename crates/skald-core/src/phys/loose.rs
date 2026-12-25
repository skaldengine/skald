//! Lose Körper: aufstellen, anstoßen, versetzen, ihre Bewegung lesen. Weiche zählen dazu.
use super::{Phys, V, g, layer::*, nature, pose, sane::*, shape, v};
use crate::scene::ColliderDesc;
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;

pub(super) fn class(d: &ColliderDesc, mass: f32) -> Group {
    if mass >= HEFT || d.carries { HEAVY } else { LIGHT }
}

impl Phys {
    #[allow(clippy::too_many_arguments)]
    pub fn dynamic(
        &mut self,
        id: u32,
        d: &ColliderDesc,
        model: &str,
        p: Vec3,
        q: Quat,
        scale: Vec3,
        mass: f32,
    ) -> Result<()> {
        ensure!(
            d.shape != "mesh",
            "a loose body cannot use the collider shape 'mesh', give it a hull, box, sphere, capsule or cylinder"
        );
        if let Some(b) = shape::builder(d, scale, self.meshes.get(model))? {
            let body = nature::body(RigidBodyBuilder::dynamic(), d)?;
            let body = body.ccd_enabled(d.fast).pose(pose(p, q)).user_data(id as u128);
            let heft = nature::weight(&b.shape, d, scale, mass);
            let base = class(d, mass);
            let shape = self.dress(b.translation(v(d.offset * scale)).mass_properties(heft), d, id, base)?;
            let shape = shape.active_events(ActiveEvents::COLLISION_EVENTS);
            let (h, _) = self.w.insert(body, shape);
            self.bodies.insert(id, h);
        }
        Ok(())
    }
    pub fn impulse(&mut self, id: u32, dv: Vec3, spin: Vec3) {
        if !sound("a new speed of", id, &[dv, spin]) {
            return;
        }
        if let Some(mid) = self.flesh_mid(id) {
            return self.shove_flesh(id, |p| dv + spin.cross(p - mid));
        }
        let Some(h) = self.trunk(id) else { return };
        self.free_far(h);
        if let Some(b) = self.w.bodies.get_mut(h) {
            let (l, a) = (g(b.linvel()) + dv, g(b.angvel()) + spin);
            b.set_linvel(v(l), true);
            b.set_angvel(v(a), true);
        }
    }
    /// Losen Körper versetzen. Seine Geschwindigkeit behält er nur mit `keep`.
    pub fn put(&mut self, id: u32, p: Vec3, q: Quat, keep: bool) {
        if !sound("a new place of", id, &[p]) || !sound_turn(q) {
            return;
        }
        let Some(h) = self.bodies.get(&id).copied() else { return };
        // Wer fern wartet, macht sonst später mit dem Schwung von früher weiter
        self.free_far(h);
        if let Some(b) = self.w.bodies.get_mut(h) {
            b.set_position(pose(p, q), true);
            if !keep {
                b.set_linvel(V::ZERO, true);
                b.set_angvel(V::ZERO, true);
            }
        }
    }
    pub fn is_there(&self, id: u32) -> bool {
        self.bodies.contains_key(&id) || self.fixed.contains_key(&id) || self.ruins.contains_key(&id)
    }
    pub fn sleeps(&self, id: u32) -> bool {
        self.bodies.get(&id).and_then(|h| self.w.bodies.get(*h)).is_some_and(|b| b.is_sleeping())
    }
    /// Geschwindigkeit und Drehung eines losen Körpers, dazu seine Masse und ob er ruht
    pub fn motion(&self, id: u32) -> Option<(Vec3, Vec3, f32, bool)> {
        if self.flesh.contains_key(&id) {
            return self.flesh_motion(id);
        }
        let h = *self.bodies.get(&id)?;
        let b = self.w.bodies.get(h)?;
        let (vel, spin) = self.paused(h).unwrap_or((g(b.linvel()), g(b.angvel())));
        Some((vel, spin, b.mass(), b.is_sleeping()))
    }
}

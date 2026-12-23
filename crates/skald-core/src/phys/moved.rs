//! Was in diesem Bild umzog, Festes wie schweres Loses: Wer darauf steht, fährt mit.
use super::{Phys, g, v};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;

/// Umzug eines festen Körpers in einem Bild
#[derive(Clone, Copy, Debug)]
pub struct Moved {
    pub(super) handle: ColliderHandle,
    pub id: u32,
    /// Lage seines Dings vorher und nachher
    pub from: (Vec3, Quat),
    pub to: (Vec3, Quat),
}
impl Moved {
    /// Umzug eines Dings, das keinen eigenen Körper haben muss
    pub fn of(id: u32, from: (Vec3, Quat), to: (Vec3, Quat)) -> Self {
        Self { handle: ColliderHandle::invalid(), id, from, to }
    }
}
impl Phys {
    pub fn note(&mut self, id: u32, from: (Vec3, Quat), to: (Vec3, Quat)) {
        let ruin = self.ruins.get(&id).and_then(|h| self.w.bodies.get(*h)).map(|b| b.colliders()).unwrap_or_default();
        let own = self.fixed.get(&id).into_iter().chain(ruin);
        self.moved.extend(own.map(|h| Moved { handle: *h, id, from, to }));
    }
    pub fn moved(&self) -> Vec<Moved> {
        self.moved.clone()
    }
    /// Schwere lose Körper, die sich im letzten Bild bewegt haben
    pub fn rolled(&self) -> &[Moved] {
        &self.rolled
    }
    /// Umzug eines festen oder schweren losen Dings seit dem letzten Bild
    pub fn moved_of(&self, id: u32) -> Option<Moved> {
        self.moved.iter().chain(&self.rolled).find(|m| m.id == id).copied()
    }
    /// Wie schnell sich die Stelle `p` eines Dings gerade bewegt
    pub fn speed_of(&self, id: u32, p: Vec3) -> Vec3 {
        let fixed = self.moved.iter().find(|m| m.id == id).map(|m| (m.carry(p) - p) / self.span);
        let loose = || Some(g(self.w.bodies.get(*self.bodies.get(&id)?)?.velocity_at_point(v(p))));
        fixed.or_else(loose).unwrap_or(Vec3::ZERO)
    }
}

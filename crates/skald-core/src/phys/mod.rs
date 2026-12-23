//! Körper und Kollisionen. Boden kommt aus der Höhenkarte, alles andere aus einfachen Formen.
#[cfg(test)]
mod afloat;
mod ask;
mod capsule;
mod cast;
mod column;
mod float;
mod ground;
mod hull;
mod rock;
mod segment;
mod shape;
mod solid;
mod stone;
mod tiles;
mod touch;

pub use capsule::Build;
pub use cast::Hit;
pub use float::{Wake, Water};
pub use ground::{Footing, Ground};
pub use hull::{BoatDesc, Helm};
pub use rock::{Moving, Rock};
pub use segment::seg_seg;
pub use shape::solid_mesh;
pub use solid::Solid;
pub use stone::Stone;
pub use touch::{Blob, Touch};

use crate::scene::ColliderDesc;
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

type V = rapier3d::math::Vector;
fn v(a: Vec3) -> V {
    V::new(a.x, a.y, a.z)
}
fn g(a: V) -> Vec3 {
    Vec3::new(a.x, a.y, a.z)
}
fn pose(p: Vec3, q: Quat) -> Pose {
    Pose::from_parts(v(p), rapier3d::math::Rotation::from_xyzw(q.x, q.y, q.z, q.w))
}

pub struct Phys {
    pub w: PhysicsWorld,
    /// Geordnet, damit jeder Lauf gleich rechnet
    bodies: BTreeMap<u32, RigidBodyHandle>,
    fixed: HashMap<u32, ColliderHandle>,
    /// Dreiecke der Modelle, deren Dinge `shape = "mesh"` haben
    pub meshes: HashMap<String, Arc<TriMesh>>,
    /// Kacheln des Geländes unter den losen Teilen
    soil: BTreeMap<(i32, i32), ColliderHandle>,
    /// Feste Körper, die in diesem Bild umgezogen sind, und seine Dauer
    moved: Vec<Moved>,
    span: f32,
    /// Wo sich Festes geändert hat, falls jemand zuhört
    stirred: Option<Vec<Moving>>,
    /// Quader, in denen feste Körper dazukamen, gingen oder umzogen. Gerechnetes Wasser tastet dort neu ab
    pub touched: Vec<(Vec3, Vec3)>,
    /// Auftrieb der losen Teile, siehe `hull.rs`
    hulls: BTreeMap<u32, hull::Hull>,
}
/// Umzug eines festen Körpers in einem Bild
#[derive(Clone, Copy, Debug)]
pub struct Moved {
    handle: ColliderHandle,
    pub id: u32,
    /// Lage seines Dings vorher und nachher
    pub from: (Vec3, Quat),
    pub to: (Vec3, Quat),
}

/// Gruppe eines Körpers und die Gruppen, mit denen er zusammenstößt:
/// 1 = feste Dinge, 2 = Boden, 3 = lose Teile, 4 = Figuren und Sehstrahlen
fn group(own: Group, with: Group) -> InteractionGroups {
    InteractionGroups::new(own, with, InteractionTestMode::And)
}

impl Default for Phys {
    /// Eine leere Welt, die mit geteilten Steinen umgehen kann
    fn default() -> Self {
        let mut w = PhysicsWorld::default();
        w.narrow_phase = NarrowPhase::with_query_dispatcher(ask::Ask);
        Self {
            w,
            bodies: BTreeMap::new(),
            fixed: HashMap::new(),
            meshes: HashMap::new(),
            soil: BTreeMap::new(),
            moved: vec![],
            span: 0.0,
            stirred: None,
            touched: vec![],
            hulls: BTreeMap::new(),
        }
    }
}
impl Phys {
    pub fn fixed(&mut self, id: u32, d: &ColliderDesc, model: &str, p: Vec3, q: Quat, scale: Vec3) -> Result<()> {
        if let Some(b) = shape::builder(d, scale, self.meshes.get(model))? {
            let b = b
                .position(pose(p + q * (d.offset * scale), q))
                .user_data(id as u128)
                .collision_groups(self.fixed_group(id));
            self.fixed.insert(id, self.w.insert_collider(b, None));
            self.touch(id);
        }
        Ok(())
    }
    /// Das Deck eines Boots trägt nur Figuren. Gegen alles andere stößt sein Rumpf, siehe `hull.rs`
    fn fixed_group(&self, id: u32) -> InteractionGroups {
        group(Group::GROUP_1, if self.hulls.contains_key(&id) { Group::GROUP_4 } else { Group::ALL })
    }
    /// Festen Körper an die neue Lage und Größe seines Dings setzen.
    pub fn place(&mut self, id: u32, d: &ColliderDesc, model: &str, p: Vec3, q: Quat, scale: Vec3) {
        self.touch(id);
        if let Some(c) = self.fixed.get(&id).and_then(|h| self.w.colliders.get_mut(*h))
            && let Ok(Some(b)) = shape::builder(d, scale, self.meshes.get(model))
        {
            c.set_position(pose(p + q * (d.offset * scale), q));
            c.set_shape(b.shape);
            // Figuren tasten noch in diesem Bild danach
            let bounds = c.compute_aabb();
            self.w.broad_phase.set_aabb(&self.w.integration_parameters, self.fixed[&id], bounds);
        }
        self.touch(id);
    }
    /// Merken, wo ein fester Körper liegt. Das Deck eines Boots zählt nicht, um das Boot kümmert sich `float`.
    fn touch(&mut self, id: u32) {
        if let Some(c) = self.fixed.get(&id).and_then(|h| self.w.colliders.get(*h))
            && !self.hulls.contains_key(&id)
        {
            let b = c.compute_aabb();
            let (low, high) = (g(b.mins), g(b.maxs));
            self.touched.push((low, high));
            if let Some(s) = &mut self.stirred {
                s.push((id, low, high));
            }
        }
    }
    /// Beginn eines Bildes: noch nichts ist umgezogen
    pub fn begin(&mut self, dt: f32) {
        self.moved.clear();
        self.span = dt.max(1e-3);
    }
    pub fn note(&mut self, id: u32, from: (Vec3, Quat), to: (Vec3, Quat)) {
        self.moved.extend(self.fixed.get(&id).map(|h| Moved { handle: *h, id, from, to }));
    }
    pub fn moved(&self) -> Vec<Moved> {
        self.moved.clone()
    }
    pub fn moved_of(&self, id: u32) -> Option<Moved> {
        self.moved.iter().find(|m| m.id == id).copied()
    }
    /// Wie schnell sich die Stelle `p` eines Dings gerade bewegt
    pub fn speed_of(&self, id: u32, p: Vec3) -> Vec3 {
        self.moved.iter().find(|m| m.id == id).map_or(Vec3::ZERO, |m| (m.carry(p) - p) / self.span)
    }
    pub fn dynamic(&mut self, id: u32, d: &ColliderDesc, p: Vec3, q: Quat, scale: Vec3, mass: f32) -> Result<()> {
        ensure!(
            d.shape != "mesh",
            "a loose body cannot use the collider shape 'mesh', give it a box, sphere, capsule or cylinder"
        );
        if let Some(b) = shape::builder(d, scale, None)? {
            let body = RigidBodyBuilder::dynamic()
                .pose(pose(p, q))
                .linear_damping(0.15)
                .angular_damping(0.4)
                .user_data(id as u128);
            let shape = b
                .translation(v(d.offset * scale))
                .mass(mass)
                .restitution(0.18)
                .user_data(id as u128)
                .collision_groups(group(Group::GROUP_3, Group::ALL));
            let (h, _) = self.w.insert(body, shape);
            self.bodies.insert(id, h);
        }
        Ok(())
    }
    pub fn remove(&mut self, id: u32) {
        self.touch(id);
        self.hulls.remove(&id);
        if let Some(h) = self.bodies.remove(&id) {
            self.w.remove_body(h);
        }
        if let Some(h) = self.fixed.remove(&id) {
            self.w.remove_collider(h);
        }
    }
    pub fn impulse(&mut self, id: u32, dv: Vec3, spin: Vec3) {
        if let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get_mut(*h)) {
            let (l, a) = (g(b.linvel()) + dv, g(b.angvel()) + spin);
            b.set_linvel(v(l), true);
            b.set_angvel(v(a), true);
        }
    }
    /// Lose Teile bewegen. Meldet neue Lagen.
    pub fn step(&mut self, dt: f32, mut f: impl FnMut(u32, Vec3, Quat)) {
        if self.bodies.is_empty() {
            // Suchbaum für Sehstrahlen und Figuren trotzdem aktuell halten
            self.w.detect_collisions(&(), &());
            return;
        }
        self.w.integration_parameters.dt = dt.max(1e-4);
        self.w.step();
        for (id, h) in &self.bodies {
            let b = &self.w.bodies[*h];
            let (p, r) = (b.translation(), b.rotation());
            f(*id, g(p), Quat::from_xyzw(r.x, r.y, r.z, r.w));
        }
    }
    pub fn count(&self) -> (usize, usize) {
        (self.bodies.len(), self.w.colliders.len())
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    /// Fester Quader mit halben Kanten `half`
    pub fn boxed(p: &mut Phys, id: u32, at: Vec3, half: Vec3) {
        turned(p, id, at, half, Quat::IDENTITY);
    }
    pub fn turned(p: &mut Phys, id: u32, at: Vec3, half: Vec3, q: Quat) {
        let d = ColliderDesc { shape: "box".into(), size: half.to_array().into(), offset: Vec3::ZERO };
        p.fixed(id, &d, "", at, q, Vec3::ONE).unwrap();
    }
}

//! Körper und Kollisionen. Boden kommt aus der Höhenkarte, alles andere aus einfachen Formen.
#[cfg(test)]
mod afloat;
mod capsule;
mod car;
mod cast;
mod chips;
mod column;
mod field;
mod float;
mod ground;
mod hang;
mod hits;
mod hull;
mod joint;
mod layer;
mod limb;
mod look;
mod many;
mod men;
mod rock;
mod segment;
mod shape;
mod sketch;
mod solid;
mod tiles;
mod touch;
mod wall;

pub use capsule::Build;
pub use car::Pedals;
pub use cast::Hit;
pub use chips::{Clump, NewClump, RUB, Shells};
pub use float::{Wake, Water};
pub use ground::{Footing, Ground};
pub use hits::Contact;
pub use hull::{BoatDesc, Helm};
pub use joint::{Drive, End};
pub use layer::{HEFT, Rules, Tag};
pub use limb::{LimbDesc, LimbId, Motion, TieId};
pub use look::Sight;
pub use men::Bump;
pub use rock::{Moving, Rock};
pub use segment::seg_seg;
pub use shape::Faces;
pub use solid::Solid;
pub use touch::{Blob, Touch};

use crate::scene::ColliderDesc;
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use layer::{DECK, FIXED, HEAVY, LIGHT};
use rapier3d::prelude::*;
use std::collections::{BTreeMap, HashMap};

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

#[derive(Default)]
pub struct Phys {
    pub w: PhysicsWorld,
    /// Geordnet, damit jeder Lauf gleich rechnet
    bodies: BTreeMap<u32, RigidBodyHandle>,
    fixed: HashMap<u32, ColliderHandle>,
    /// Dreiecke und Hüllen der Modelle, deren Dinge `shape = "mesh"` oder `"hull"` haben
    pub meshes: HashMap<String, Faces>,
    pub rules: Rules,
    joints: joint::Joints,
    apart: joint::Apart,
    /// Leiber der Figuren, wie lose Teile sie spüren
    men: BTreeMap<u32, RigidBodyHandle>,
    /// Glieder schlaffer Figuren nach Ding und Knochen
    limbs: BTreeMap<(u32, usize), RigidBodyHandle>,
    /// Bewegliche Körper, die zu keinem Ding gehören: Glieder und Bruchstücke
    others: usize,
    cars: Vec<car::Car>,
    ear: hits::Ear,
    heard: Vec<Contact>,
    /// Kacheln des Geländes unter den losen Teilen
    soil: BTreeMap<(i32, i32), ColliderHandle>,
    /// Feste Körper, die in diesem Bild umgezogen sind, und seine Dauer
    moved: Vec<Moved>,
    /// Schwere lose Körper, die sich im letzten Bild bewegt haben
    rolled: Vec<Moved>,
    span: f32,
    /// Feste Zahl von Kernen, 0 = so viele, wie sich lohnen
    pub threads: usize,
    /// Wo sich Festes geändert hat, falls jemand zuhört
    stirred: Option<Vec<Moving>>,
    /// Quader, in denen feste Körper dazukamen, gingen oder umzogen. Gerechnetes Wasser tastet dort neu ab
    pub touched: Vec<(Vec3, Vec3)>,
    /// Auftrieb der losen Teile, siehe `hull.rs`
    hulls: BTreeMap<u32, hull::Hull>,
    /// Dasselbe für Glieder und Bruchstücke
    adrift: BTreeMap<(u32, u32), hull::Hull>,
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

impl Phys {
    pub fn new(rules: Rules) -> Self {
        Self { rules, ..Default::default() }
    }
    pub fn fixed(&mut self, id: u32, d: &ColliderDesc, model: &str, p: Vec3, q: Quat, scale: Vec3) -> Result<()> {
        if let Some(b) = shape::builder(d, scale, self.meshes.get(model))? {
            let b = self.dress(b.position(pose(p + q * (d.offset * scale), q)), d, id, FIXED)?;
            let b = if self.is_deck(id) { b.collision_groups(DECK) } else { b };
            self.fixed.insert(id, self.w.insert_collider(b, None));
            self.touch(id);
        }
        Ok(())
    }
    /// Das Deck eines Boots trägt nur Figuren. Gegen alles andere stößt sein Rumpf, siehe `hull.rs`
    fn is_deck(&self, id: u32) -> bool {
        self.hulls.get(&id).is_some_and(|h| h.boat.is_some())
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
            && !self.is_deck(id)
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
        self.sweep_joints();
        self.sweep_cars();
        self.span = dt.max(1e-3);
    }
    pub fn note(&mut self, id: u32, from: (Vec3, Quat), to: (Vec3, Quat)) {
        self.moved.extend(self.fixed.get(&id).map(|h| Moved { handle: *h, id, from, to }));
    }
    pub fn moved(&self) -> Vec<Moved> {
        self.moved.clone()
    }
    /// Schwere lose Körper, die sich im letzten Bild bewegt haben
    pub fn rolled(&mut self) -> Vec<Moved> {
        std::mem::take(&mut self.rolled)
    }
    pub fn moved_of(&self, id: u32) -> Option<Moved> {
        self.moved.iter().find(|m| m.id == id).copied()
    }
    /// Wie schnell sich die Stelle `p` eines Dings gerade bewegt
    pub fn speed_of(&self, id: u32, p: Vec3) -> Vec3 {
        let fixed = self.moved.iter().find(|m| m.id == id).map(|m| (m.carry(p) - p) / self.span);
        let loose = || Some(g(self.w.bodies.get(*self.bodies.get(&id)?)?.velocity_at_point(v(p))));
        fixed.or_else(loose).unwrap_or(Vec3::ZERO)
    }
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
            let body = RigidBodyBuilder::dynamic()
                .ccd_enabled(d.fast)
                .pose(pose(p, q))
                .linear_damping(0.15)
                .angular_damping(0.4)
                .user_data(id as u128);
            let base = if mass >= HEFT || d.carries { HEAVY } else { LIGHT };
            let shape = self.dress(b.translation(v(d.offset * scale)).mass(mass), d, id, base)?;
            let shape = shape.active_events(ActiveEvents::COLLISION_EVENTS);
            let (h, _) = self.w.insert(body, shape);
            self.bodies.insert(id, h);
        }
        Ok(())
    }
    pub fn remove(&mut self, id: u32) {
        self.drop_limbs(id);
        if let Some(h) = self.men.remove(&id) {
            self.w.remove_body(h);
        }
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
    /// Losen Körper versetzen. Seine Geschwindigkeit behält er nur mit `keep`.
    pub fn put(&mut self, id: u32, p: Vec3, q: Quat, keep: bool) {
        if let Some(b) = self.bodies.get(&id).and_then(|h| self.w.bodies.get_mut(*h)) {
            b.set_position(pose(p, q), true);
            if !keep {
                b.set_linvel(V::ZERO, true);
                b.set_angvel(V::ZERO, true);
            }
        }
    }
    /// Geschwindigkeit und Drehung eines losen Körpers, dazu seine Masse und ob er ruht
    pub fn motion(&self, id: u32) -> Option<(Vec3, Vec3, f32, bool)> {
        let b = self.w.bodies.get(*self.bodies.get(&id)?)?;
        Some((g(b.linvel()), g(b.angvel()), b.mass(), b.is_sleeping()))
    }
    /// Lose Teile bewegen. Meldet neue Lagen.
    pub fn step(&mut self, dt: f32, mut f: impl FnMut(u32, Vec3, Quat)) {
        self.heard.clear();
        if self.bodies.is_empty() && self.others == 0 {
            // Suchbaum für Sehstrahlen und Figuren trotzdem aktuell halten
            self.w.detect_collisions(&(), &());
            return;
        }
        // Lange Bilder in Stücken rechnen, sonst rutschen Stapel und Ketten reißen
        let n = self.rules.steps * (dt * 60.0 / 1.25).ceil().clamp(1.0, 4.0) as u32;
        self.w.gravity = v(self.rules.gravity);
        self.w.integration_parameters.num_solver_iterations = self.rules.iterations;
        self.w.integration_parameters.dt = (dt / n as f32).max(1e-4);
        self.share_out();
        for _ in 0..n {
            self.w.step_with_events(&self.apart, &self.ear);
        }
        self.hear();
        for (id, h) in &self.bodies {
            let b = &self.w.bodies[*h];
            let (p, r) = (g(b.translation()), b.rotation());
            let q = Quat::from_xyzw(r.x, r.y, r.z, r.w);
            // Worauf Figuren stehen können, trägt sie im nächsten Bild mit
            let firm = |c: &ColliderHandle| self.w.colliders[*c].collision_groups().memberships.contains(HEAVY);
            if !b.is_sleeping()
                && b.colliders().first().is_some_and(firm)
                && !self.hulls.get(id).is_some_and(|h| h.boat.is_some())
            {
                let dt = self.w.integration_parameters.dt * n as f32;
                let turn = Quat::from_scaled_axis(g(b.angvel()) * dt);
                let from = (p - g(b.velocity_at_point(v(p))) * dt, turn.inverse() * q);
                self.rolled.extend(b.colliders().first().map(|c| Moved { handle: *c, id: *id, from, to: (p, q) }));
            }
            f(*id, p, q);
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
        let d = ColliderDesc { shape: "box".into(), size: half.to_array().into(), ..Default::default() };
        p.fixed(id, &d, "", at, q, Vec3::ONE).unwrap();
    }
}

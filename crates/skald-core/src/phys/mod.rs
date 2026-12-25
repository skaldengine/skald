//! Körper und Kollisionen. Boden kommt aus der Höhenkarte, alles andere aus einfachen Formen.
#[cfg(test)]
mod afloat;
mod ask;
mod bundle;
mod capsule;
mod car;
mod cart;
mod cast;
mod chips;
mod column;
mod far;
mod field;
mod flesh;
mod float;
mod ground;
mod hang;
mod heap;
mod hits;
mod hull;
mod joint;
mod keep;
mod layer;
mod limb;
mod look;
mod loose;
mod many;
mod men;
mod mire;
mod moved;
mod mover;
mod nature;
mod pierce;
mod rock;
mod ruin;
mod sane;
mod segment;
mod shape;
mod sketch;
mod solid;
mod stand;
mod step;
mod stone;
mod tiles;
mod touch;
mod wall;
mod wing;

pub use bundle::Beam;
pub use capsule::{Build, Pusher};
pub use car::{Crash, Trip, spin_between};
pub use cart::Pedals;
pub use cast::{Hit, hit_ground};
pub use chips::{Clump, NewClump, RUB, Shells};
pub use flesh::FleshDesc;
pub use float::{Wake, Water};
pub use ground::{Footing, Ground};
pub use hits::Contact;
pub use hull::{BoatDesc, Helm};
pub use joint::{Drive, End, Setting};
pub use keep::Kept;
pub use layer::{HEFT, Rules, Tag};
pub use limb::{LimbDesc, LimbId, Motion, TieId};
pub use look::Sight;
pub use men::Bump;
pub use mire::{Give, Press};
pub use moved::Moved;
pub use mover::{Met, Slid, SlideDesc};
pub use pierce::{Bore, ray_capsule};
pub use rock::{Moving, Rock, mold};
pub(crate) use sane::tell;
pub use segment::seg_seg;
pub use shape::{Faces, solid_mesh};
pub use solid::Solid;
pub use stone::Stone;
pub use touch::{Blob, Touch};
pub use wing::{Flight, Flown, PlaneDesc, Stick};

use crate::scene::ColliderDesc;
use anyhow::Result;
use glam::{Quat, Vec3};
use layer::{DECK, FIXED};
use rapier3d::prelude::*;
use std::collections::{BTreeMap, HashMap, VecDeque};

/// Ab hier gehören Nummern von Körpern zu keinem Ding: Häuser einer Simulation, danach die Pflanzen einer Landschaft
pub const NOBODY: u32 = 0xA000_0000;
/// Gehört dieser Körper einem Ding? Gelände ist 0
pub fn is_thing(body: u32) -> bool {
    body != 0 && body < NOBODY
}

type V = rapier3d::math::Vector;
#[inline]
fn v(a: Vec3) -> V {
    V::new(a.x, a.y, a.z)
}
#[inline]
fn g(a: V) -> Vec3 {
    Vec3::new(a.x, a.y, a.z)
}
#[inline]
fn pose(p: Vec3, q: Quat) -> Pose {
    Pose::from_parts(v(p), rapier3d::math::Rotation::from_xyzw(q.x, q.y, q.z, q.w))
}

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
    carts: Vec<cart::Cart>,
    ear: hits::Ear,
    heard: Vec<Contact>,
    /// Kacheln des Geländes unter den losen Teilen
    soil: BTreeMap<(i32, i32), ColliderHandle>,
    soil_most: usize,
    /// Feste Körper, die in diesem Bild umgezogen sind, und seine Dauer
    moved: Vec<Moved>,
    /// Schwere lose Körper, die sich im letzten Bild bewegt haben
    rolled: Vec<Moved>,
    span: f32,
    /// Wer am Ende des letzten Bildes schlief, nach Nummern geordnet
    dozing: Vec<u32>,
    /// Feste Zahl von Kernen, 0 = so viele, wie sich lohnen
    pub threads: usize,
    pace: many::Pace,
    /// Wo sich Festes geändert hat, falls jemand zuhört
    stirred: Option<Vec<Moving>>,
    /// Quader, in denen feste Körper dazukamen, gingen oder umzogen. Gerechnetes Wasser tastet dort neu ab
    pub touched: Vec<(Vec3, Vec3)>,
    /// Dieselben für alles, was darauf stand, siehe `stand.rs`
    pub(crate) shaken: Vec<(Vec3, Vec3)>,
    /// Auftrieb der losen Teile, siehe `hull.rs`
    hulls: BTreeMap<u32, hull::Hull>,
    /// Dasselbe für Glieder und Bruchstücke
    adrift: BTreeMap<(u32, u32), hull::Hull>,
    /// Fester Rest von Zerbrochenem, siehe `ruin.rs`
    ruins: BTreeMap<u32, RigidBodyHandle>,
    /// Trümmer in Ruhe und ihr Ding, siehe `heap.rs`
    heaps: BTreeMap<(u32, u32), heap::Heap>,
    /// Weiche Körper
    flesh: BTreeMap<u32, flesh::Flesh>,
    /// Was fern von jeder Kamera wartet, siehe `far.rs`
    still: BTreeMap<(u32, u32), far::Still>,
    /// Kann noch einmal rechnen, was schon war, siehe `keep.rs`
    again: bool,
    /// Wo sich zuletzt Festes änderte und wie viel es je war, siehe `keep.rs`
    past: VecDeque<Moving>,
    told: u64,
}
impl Default for Phys {
    /// Eine leere Welt, die mit geteilten Steinen umgehen kann
    fn default() -> Self {
        let mut w = PhysicsWorld::default();
        w.narrow_phase = NarrowPhase::with_query_dispatcher(ask::Ask);
        Self {
            w,
            bodies: Default::default(),
            fixed: Default::default(),
            meshes: Default::default(),
            rules: Default::default(),
            joints: Default::default(),
            apart: Default::default(),
            men: Default::default(),
            limbs: Default::default(),
            others: 0,
            carts: vec![],
            ear: Default::default(),
            heard: vec![],
            soil: Default::default(),
            soil_most: 0,
            moved: vec![],
            rolled: vec![],
            span: 0.0,
            pace: Default::default(),
            dozing: vec![],
            threads: 0,
            stirred: None,
            touched: vec![],
            shaken: vec![],
            hulls: Default::default(),
            adrift: Default::default(),
            ruins: Default::default(),
            heaps: Default::default(),
            flesh: Default::default(),
            still: Default::default(),
            again: false,
            past: Default::default(),
            told: 0,
        }
    }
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
            self.set_belt(id, d.belt);
            self.touch(id);
        }
        Ok(())
    }
    /// Das Deck eines Boots trägt nur Figuren. Gegen alles andere stößt sein Rumpf, siehe `hull.rs`
    fn is_deck(&self, id: u32) -> bool {
        self.hulls.get(&id).is_some_and(|h| h.boat.is_some())
    }
    /// Festen Körper an die neue Lage und Größe seines Dings setzen. Rechnet seine Form neu, bei einer Hülle dauert das
    pub fn place(&mut self, id: u32, d: &ColliderDesc, model: &str, p: Vec3, q: Quat, scale: Vec3) {
        if !sane::sound("a new place or size of", id, &[p, scale]) || !sane::sound_turn(q) {
            return;
        }
        self.touch(id);
        // Zu klein für eine Hülle: Die alte Form zieht mit um
        if let Some(c) = self.fixed.get(&id).and_then(|h| self.w.colliders.get_mut(*h))
            && let Ok(Some(b)) = shape::builder(d, scale, self.meshes.get(model))
        {
            c.set_shape(b.shape);
        }
        self.shift(id, d, p, q, scale);
    }
    /// Dasselbe für ein Ding, das seine Größe behält
    pub fn shift(&mut self, id: u32, d: &ColliderDesc, p: Vec3, q: Quat, scale: Vec3) {
        if !sane::sound("a new place of", id, &[p]) || !sane::sound_turn(q) {
            return;
        }
        self.touch(id);
        if let Some(c) = self.fixed.get(&id).and_then(|h| self.w.colliders.get_mut(*h)) {
            c.set_position(pose(p + q * (d.offset * scale), q));
            // Rapier behält Berührungen, bis sich etwas um 5 cm verschob, und bei Festem liegen sie fest in der Welt: Auf
            // einem Aufzug sänke Loses ein. Als neu gilt die Form auch, wenn es dieselbe ist, das rechnet keine Hülle
            let same = c.shared_shape().clone();
            c.set_shape(same);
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
            self.mark(id, g(b.mins), g(b.maxs));
        }
    }
    /// Beginn eines Bildes: noch nichts ist umgezogen
    pub fn begin(&mut self, dt: f32) {
        self.moved.clear();
        self.sweep_joints();
        self.age_pierce(dt);
        self.sweep_carts();
        self.span = dt.max(1e-3);
    }
    /// Alles, was zu diesem Ding gehört, auch seine schlaffen Glieder
    pub fn remove(&mut self, id: u32) {
        self.drop_limbs(id);
        self.clear(id);
    }
    /// Nur der Körper des Dings. Fällt es gerade als Figur, liegen seine Glieder weiter da
    pub fn clear(&mut self, id: u32) {
        if let Some(h) = self.men.remove(&id) {
            self.w.remove_body(h);
        }
        self.touch(id);
        self.drop_flesh(id);
        self.hulls.remove(&id);
        if let Some(h) = self.bodies.remove(&id) {
            self.w.remove_body(h);
        }
        self.apart.belts.remove(&id);
        if let Some(h) = self.fixed.remove(&id) {
            self.w.remove_collider(h);
        }
    }
    pub fn count(&self) -> (usize, usize) {
        (self.bodies.len(), self.w.colliders.len())
    }
}

#[cfg(test)]
pub mod tests;

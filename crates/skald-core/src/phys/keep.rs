//! Den Stand aller Körper festhalten und zurückholen, damit ein Spiel ein paar Schritte zurückspulen kann.
use super::{Phys, hull::Hull};
use rapier3d::prelude::*;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone)]
pub struct Kept {
    islands: IslandManager,
    broad: BroadPhaseBvh,
    narrow: NarrowPhase,
    all: RigidBodySet,
    shapes: ColliderSet,
    joints: ImpulseJointSet,
    chains: MultibodyJointSet,
    bodies: BTreeMap<u32, RigidBodyHandle>,
    fixed: HashMap<u32, ColliderHandle>,
    soil: BTreeMap<(i32, i32), ColliderHandle>,
    hulls: BTreeMap<u32, Hull>,
}
impl Phys {
    pub fn keep(&self) -> Kept {
        let w = &self.w;
        Kept {
            islands: w.islands.clone(),
            broad: w.broad_phase.clone(),
            narrow: w.narrow_phase.clone(),
            all: w.bodies.clone(),
            shapes: w.colliders.clone(),
            joints: w.impulse_joints.clone(),
            chains: w.multibody_joints.clone(),
            bodies: self.bodies.clone(),
            fixed: self.fixed.clone(),
            soil: self.soil.clone(),
            hulls: self.hulls.clone(),
        }
    }
    pub fn go_back(&mut self, k: &Kept) {
        let (k, w) = (k.clone(), &mut self.w);
        (w.islands, w.broad_phase, w.narrow_phase) = (k.islands, k.broad, k.narrow);
        (w.bodies, w.colliders) = (k.all, k.shapes);
        (w.impulse_joints, w.multibody_joints) = (k.joints, k.chains);
        (self.bodies, self.fixed, self.soil, self.hulls) = (k.bodies, k.fixed, k.soil, k.hulls);
        self.moved.clear();
    }
}

use crate::{
    phys::{End, Grab},
    world::{Entity, World},
};
use anyhow::Result;
use glam::{Quat, Vec3};

const HERE: (Vec3, Quat) = (Vec3::ZERO, Quat::IDENTITY);

enum Side {
    Gone,
    Away,
    Here(Grab),
}

impl World {
    pub(super) fn rest(&mut self, id: u32) -> Result<()> {
        let off = !self.tree.is_active(id);
        self.phys.rest_flesh(id, off);
        self.rest2(id);
        self.park(id, off)
    }
    pub(in crate::world) fn rest_ties(&mut self) {
        let Self { phys, tree, .. } = self;
        phys.rest_joints(|id| !tree.is_active(id));
        phys.pin_flesh(|id| !tree.is_active(id));
    }
    pub(crate) fn wake_ties(&mut self) {
        for (id, [a, b]) in self.phys.resting_joints() {
            match [self.side(a), self.side(b)] {
                [Side::Gone, _] | [_, Side::Gone] => self.phys.unjoin(id),
                [Side::Here(a), Side::Here(b)] => self.phys.wake_joint(id, [a, b]),
                _ => {}
            }
        }
        let Self { phys, entities, .. } = self;
        phys.grip_flesh(|id| entities.at(id).is_some());
    }
    fn needs_body(&self, id: u32) -> bool {
        let heavy = |e: &Entity| e.boat.is_some() || e.body.as_ref().is_some_and(|b| b.mass > 0.0);
        self.car(id).is_some() || self.get(id).is_some_and(heavy)
    }
    fn side(&self, (end, broken): (End, bool)) -> Side {
        if end.id == 0 || broken {
            return Side::Here(Grab { end, at: HERE, by: HERE });
        }
        if self.get(end.id).is_none() {
            return Side::Gone;
        }
        if !self.tree.is_active(end.id) {
            return Side::Away;
        }
        let (end, by) = match self.grip(end) {
            Some((host, by)) => (host, (by.pos, by.rot)),
            None => (end, HERE),
        };
        let whole = end.bone.is_none() && !self.wrecks.list.contains_key(&end.id);
        if whole && self.needs_body(end.id) && !self.phys.is_loose(end.id) {
            return Side::Away;
        }
        self.end_at(end).map_or(Side::Gone, |at| Side::Here(Grab { end, at, by }))
    }
}

#[cfg(test)]
mod tests;

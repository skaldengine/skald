use super::{Link, Stage, Tree};
use crate::{
    scene::object::Place,
    world::{AttachTo, Entity, Things, World},
};
use anyhow::{Result, ensure};
use glam::Vec3;

impl AttachTo {
    pub fn is_root(self) -> bool {
        matches!(self, Self::Root)
    }
}
impl Entity {
    pub fn world_place(&self) -> Place {
        Place { pos: self.pos, rot: self.rot, scale: self.scale }
    }
}
impl Stage for Things {
    fn place(&self, id: u32) -> Place {
        self.at(id).map_or_else(Place::default, |i| self[i].world_place())
    }
    fn put(&mut self, id: u32, place: Place) {
        let Some(i) = self.at(id).filter(|i| self[*i].world_place() != place) else { return };
        let e = &mut self[i];
        (e.pos, e.rot, e.scale) = (place.pos, place.rot, place.scale);
    }
    fn is_free(&self, id: u32) -> bool {
        self.at(id).map(|i| &self[i]).is_some_and(|e| {
            let loose = e.body.as_ref().is_some_and(|b| b.mass > 0.0);
            loose || e.char.is_some() || e.boat.is_some() || e.plane.is_some() || e.is_free2()
        })
    }
    fn socket(&self, id: u32, socket: AttachTo) -> Place {
        let Some(e) = self.at(id).map(|i| &self[i]) else { return Place::default() };
        let held = e.char.as_ref().and_then(|c| match socket {
            AttachTo::Root => None,
            AttachTo::Hand(k) => c.anim.weapon.get(k).map(|m| m.to_scale_rotation_translation()),
            AttachTo::Bone(b) => c.anim.global.get(b).map(|(rot, pos)| (Vec3::ONE, *rot, *pos)),
        });
        held.map_or(e.world_place(), |(size, rot, pos)| Place { pos, rot, scale: size * e.scale })
    }
}
impl World {
    pub fn hang_below(&mut self, id: u32, parent: Option<u32>, local: Place, socket: AttachTo) -> Result<()> {
        let known = self.get(id).is_some() && parent.is_none_or(|p| self.get(p).is_some());
        ensure!(known, "this object no longer exists");
        let place = parent.map_or(local, |p| self.entities.socket(p, socket).below(local));
        self.may_hang(id, Link { parent, local, socket, active: true }, place)?;
        self.tree.hang(id, parent, local, socket)?;
        self.entities.put(id, place);
        self.settle();
        self.seat_below(id)
    }
    pub fn hang_in_place(&mut self, id: u32, parent: Option<u32>) -> Result<()> {
        let own = Stage::place(&self.entities, id);
        let local = parent.map_or(own, |p| own.seen_from(Stage::place(&self.entities, p)));
        self.hang_below(id, parent, local, AttachTo::Root)
    }
    pub fn place_object(&mut self, id: u32, place: Place) {
        let link = self.tree.link(id);
        let local = link.parent.map_or(place, |p| place.seen_from(self.entities.socket(p, link.socket)));
        self.tree.set_local(id, local);
        self.entities.put(id, place);
    }
    pub fn place_locally(&mut self, id: u32, local: Place) {
        let link = self.tree.link(id);
        let place = link.parent.map_or(local, |p| self.entities.socket(p, link.socket).below(local));
        self.tree.set_local(id, local);
        self.entities.put(id, place);
    }
    pub fn settle(&mut self) {
        if self.tree.is_empty() {
            return;
        }
        let mut tree: Tree = std::mem::take(&mut self.tree);
        tree.settle(&mut self.entities);
        self.tree = tree;
    }
}

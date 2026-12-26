use super::{Link, Stage, Tree};
use crate::{
    scene::object::{DEPTH, Place},
    world::{AttachTo, Entity, World},
};
use anyhow::{Result, ensure};

impl AttachTo {
    pub fn is_root(self) -> bool {
        matches!(self, Self::Root)
    }
    pub fn on_bone(self) -> bool {
        matches!(self, Self::Hand(_) | Self::Bone(_))
    }
}
impl Entity {
    pub fn world_place(&self) -> Place {
        Place { pos: self.pos, rot: self.rot, scale: self.scale }
    }
    pub fn parent(&self) -> Option<u32> {
        self.bond.parent
    }
    pub fn is_child(&self) -> bool {
        self.bond.parent.is_some()
    }
    pub fn is_off(&self) -> bool {
        self.bond.off
    }
    pub fn is_drawn(&self) -> bool {
        self.visible && !self.bond.off && !self.bond.veiled
    }
}
impl World {
    pub fn hang_below(&mut self, id: u32, parent: Option<u32>, local: Place, socket: AttachTo) -> Result<()> {
        let known = self.get(id).is_some() && parent.is_none_or(|p| self.get(p).is_some());
        ensure!(known, "this object no longer exists");
        let place = parent.map_or(local, |p| self.carrier(p, socket).below(local));
        self.may_hang(id, Link { parent, local, socket, active: true }, place)?;
        if parent.is_some() && self.tree.parent(id) == parent {
            self.tree.refit(id, local, socket);
        } else {
            self.tree.hang(id, parent, local, socket)?;
        }
        self.entities.put(id, place);
        self.entities.tie(id, |b| b.parent = parent);
        if let Some(up) = parent {
            self.entities.tie(up, |_| {});
        }
        if !self.tree.children(id).is_empty() {
            self.settle();
        }
        if !self.tree.is_active(id) {
            self.rest_ties();
        }
        self.seat_below(id)
    }
    pub fn hang_in_place(&mut self, id: u32, parent: Option<u32>) -> Result<()> {
        let own = self.place_now(id);
        let local = parent.map_or(own, |p| own.seen_from(self.place_now(p)));
        self.hang_below(id, parent, local, AttachTo::Root)
    }
    pub fn hung(&self, id: u32) -> Option<Link> {
        let link = self.tree.link(id);
        (link.parent.is_some() && !(link.socket.is_root() && self.entities.is_free(id))).then_some(link)
    }
    pub fn let_go(&mut self, id: u32) {
        if self.tree.parent(id).is_some() {
            let place = self.place_now(id);
            if let Err(e) = self.hang_below(id, None, place, AttachTo::Root) {
                log::warn!("an object was let go: {e:#}");
            }
        }
    }
    pub fn place_object(&mut self, id: u32, place: Place) {
        let link = self.tree.link(id);
        if let Some(up) = link.parent {
            let local = place.seen_from(self.carrier(up, link.socket));
            self.tree.set_local(id, local);
        }
        self.entities.put(id, place);
    }
    pub fn place_locally(&mut self, id: u32, local: Place) {
        let link = self.tree.link(id);
        let Some(up) = link.parent else { return self.entities.put(id, local) };
        let place = self.carrier(up, link.socket).below(local);
        self.tree.set_local(id, local);
        self.entities.put(id, place);
    }
    pub fn place_now(&self, id: u32) -> Place {
        let (mut way, mut last, mut from) = ([id; DEPTH], 0, 0);
        for up in self.tree.above(id) {
            last += 1;
            way[last] = up;
            if self.entities.is_stale(up) {
                from = last;
            }
        }
        if from == 0 {
            return self.entities.place(id);
        }
        let from = (from + 1).min(last);
        let mut place = self.entities.place(way[from]);
        for k in (0..from).rev() {
            let (id, link) = (way[k], self.tree.link(way[k]));
            place = match link.socket {
                AttachTo::Root if self.entities.is_free(id) => self.entities.place(id),
                on if on.on_bone() => self.entities.socket(way[k + 1], on).below(link.local),
                _ => place.below(link.local),
            };
        }
        place
    }
    pub fn settle(&mut self) {
        self.settle_tree();
    }
    pub(super) fn settle_tree(&mut self) -> usize {
        if self.tree.is_idle() {
            return 0;
        }
        let mut tree: Tree = std::mem::take(&mut self.tree);
        let mut next = 0;
        while let Some(i) = self.entities.stale(next) {
            tree.touch(self.entities[i].id);
            next = i + 1;
        }
        let seen = tree.settle(&mut self.entities);
        self.tree = tree;
        seen
    }
    pub(crate) fn carrier(&self, up: u32, socket: AttachTo) -> Place {
        if socket.on_bone() { self.entities.socket(up, socket) } else { self.place_now(up) }
    }
}

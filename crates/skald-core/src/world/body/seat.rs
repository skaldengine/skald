use crate::{
    phys::{End, Form, Seat},
    scene::object::Place,
    world::{
        Entity, Stir, World,
        tree::{Link, Stage},
    },
};
use anyhow::{Context, Result, ensure};
use glam::Vec3;

impl World {
    pub fn activate(&mut self, id: u32, on: bool) -> Result<()> {
        ensure!(self.get(id).is_some(), "this object no longer exists");
        if self.tree.link(id).active == on {
            return Ok(());
        }
        self.tree.switch(id, on);
        self.settle();
        for id in self.tree.stretch(id) {
            if !on && self.get(id).and_then(|e| e.char.as_ref()).is_some_and(|c| c.doll.is_some()) {
                self.stand(id);
            }
        }
        self.rest_ties();
        let done = self.seat_below(id);
        if done.is_err() {
            self.tree.switch(id, !on);
            self.settle();
            self.seat_below(id)?;
        }
        self.start_carts();
        self.wake_ties();
        done
    }
    pub(in crate::world) fn may_hang(&self, id: u32, link: Link, place: Place) -> Result<()> {
        if self.host_above(link).is_some() { self.may_join(id, place) } else { Ok(()) }
    }
    pub(super) fn may_carry(&self, id: u32) -> Result<()> {
        if self.get(id).is_some_and(|e| e.boat.is_some()) {
            return Ok(());
        }
        let below = self.tree.children(id).iter().filter(|c| self.tree.link(**c).socket.is_root());
        below.copied().try_for_each(|c| self.may_join(c, self.place_now(c)))
    }
    fn may_join(&self, top: u32, place: Place) -> Result<()> {
        for id in self.tree.stretch(top) {
            let Some(e) = self.get(id).filter(|_| self.leans_on(id, top) && !self.is_wheel(id)) else { continue };
            let Some(b) = e.body.as_ref().filter(|b| b.on) else { continue };
            let size = if id == top { place.scale } else { place.below(self.way_down(top, id)).scale };
            let grown = (size != b.at.2).then_some(size);
            self.phys.may_join(&b.desc, &e.model, grown).with_context(|| format!("'{}'", e.called()))?;
        }
        Ok(())
    }
    fn leans_on(&self, id: u32, top: u32) -> bool {
        let mut at = id;
        while !self.carries(at) && !self.entities.is_free(at) {
            let link = self.tree.link(at);
            match link.parent.filter(|_| at != top && link.socket.is_root()) {
                Some(up) => at = up,
                None => return at == top,
            }
        }
        false
    }
    pub(crate) fn seat_below(&mut self, id: u32) -> Result<()> {
        let mut done = Ok(());
        for id in self.tree.stretch(id) {
            let one = self.seat(id).and_then(|()| self.rest(id));
            done = done.and(one);
        }
        done
    }
    fn seat(&mut self, id: u32) -> Result<()> {
        let Some(i) = self.index(id) else { return Ok(()) };
        let e = &self.entities[i];
        let boat = e.boat.clone();
        let there = e.body.as_ref().is_some_and(|b| b.on) || boat.is_some();
        let want = self.seat_of(id);
        if !there || want == self.phys.seat(id) || self.wrecks.list.contains_key(&id) {
            return Ok(());
        }
        let (p, q, size) = (e.pos, e.rot, e.scale);
        let form = e.body.as_ref().filter(|b| b.at.2 == size).and_then(|_| self.phys.form(id));
        self.phys.clear(id);
        if let (Some(b), Seat::Own) = (boat, want) {
            self.phys.launch(id, &b, p, q, size.x)?;
        }
        if self.entities[i].body.as_ref().is_some_and(|b| b.on) {
            self.enter(i, want, form).with_context(|| format!("'{}'", self.entities[i].called()))?;
        }
        Ok(())
    }
    pub(super) fn enter(&mut self, i: usize, seat: Seat, form: Option<Form>) -> Result<()> {
        let id = self.entities[i].id;
        let rel = match seat {
            Seat::With(host) => {
                self.bare(host)?;
                self.place_in(host, id)
            }
            _ => Place::default(),
        };
        let Self { entities, phys, .. } = self;
        let e = &mut entities[i];
        let Some(b) = &mut e.body else { return Ok(()) };
        match seat {
            Seat::Out => {}
            Seat::With(host) => {
                phys.join_shape(id, host, &b.desc, &e.model, (rel.pos, rel.rot), rel.scale, form)?;
            }
            Seat::Own if b.mass > 0.0 => phys.dynamic(id, &b.desc, &e.model, e.pos, e.rot, e.scale, b.mass)?,
            Seat::Own => phys.fixed(id, &b.desc, &e.model, e.pos, e.rot, e.scale)?,
        }
        (b.at, b.rode) = ((e.pos, e.rot, e.scale), (e.pos, e.rot));
        Ok(())
    }
    pub(super) fn seat_of(&self, id: u32) -> Seat {
        if !self.tree.is_active(id) || self.is_wheel(id) {
            return Seat::Out;
        }
        if self.entities.is_free(id) {
            return Seat::Own;
        }
        self.host_of(id).map_or(Seat::Own, Seat::With)
    }
    pub(crate) fn host_of(&self, id: u32) -> Option<u32> {
        self.host_above(self.tree.link(id))
    }
    fn host_above(&self, mut link: Link) -> Option<u32> {
        loop {
            let up = link.parent.filter(|_| link.socket.is_root())?;
            if self.carries(up) {
                return Some(up);
            }
            if self.entities.is_free(up) {
                return None;
            }
            link = self.tree.link(up);
        }
    }
    pub fn is_carried(&self, id: u32) -> bool {
        let mut link = self.tree.link(id);
        while let Some(up) = link.parent {
            if !link.socket.is_root() || self.entities.is_free(up) || self.carries(up) {
                return true;
            }
            link = self.tree.link(up);
        }
        false
    }
    fn carries(&self, id: u32) -> bool {
        let Some(e) = self.get(id).filter(|e| e.boat.is_none()) else { return false };
        self.phys.is_loose(id) || e.is_bare() && self.tree.is_active(id) && !self.wrecks.list.contains_key(&id)
    }
    fn bare(&mut self, id: u32) -> Result<()> {
        let Some(e) = self.get(id).filter(|e| e.is_bare()) else { return Ok(()) };
        let Some(b) = e.body.clone() else { return Ok(()) };
        let (p, q, size) = (e.pos, e.rot, e.scale);
        self.phys.bare(id, &b.desc, p, q, size, b.mass)
    }
    pub(crate) fn way_down(&self, from: u32, to: u32) -> Place {
        let mut link = self.tree.link(to);
        let mut way = link.local;
        while let Some(up) = link.parent.filter(|up| *up != from) {
            link = self.tree.link(up);
            way = link.local.below(way);
        }
        way
    }
    pub(super) fn place_in(&self, host: u32, id: u32) -> Place {
        let scale = self.get(host).map_or(Vec3::ONE, |e| e.scale);
        Place { scale, ..Place::default() }.below(self.way_down(host, id))
    }
    pub(in crate::world) fn grip(&self, e: End) -> Option<(End, Place)> {
        if e.bone.is_some() || e.id == 0 || self.phys.is_loose(e.id) || self.entities.is_free(e.id) {
            return None;
        }
        let host = self.host_of(e.id)?;
        Some((End { id: host, bone: None }, self.place_in(host, e.id)))
    }
    pub(crate) fn teleport(&mut self, id: u32, set: impl Fn(&mut Entity, Option<Vec3>)) {
        let was = self.place_now(id);
        let mut free = self.tree.stretch(id);
        free.retain(|c| *c != id && self.entities.is_free(*c));
        let seen = |c: u32| Stage::place(&self.entities, c).seen_from(was);
        let free: Vec<(u32, Place)> = free.into_iter().map(|c| (c, seen(c))).collect();
        if let Some(e) = self.get_mut(id) {
            set(e, None);
        }
        let now = Stage::place(&self.entities, id);
        self.place_object(id, now);
        for (c, way) in free {
            let Some(e) = self.get_mut(c) else { continue };
            let to = Place { scale: e.scale, ..now.below(way) };
            e.rot = to.rot;
            set(e, Some(to.pos));
            self.place_object(c, to);
        }
        self.settle();
    }
}
impl Entity {
    pub(in crate::world) fn called(&self) -> &str {
        if self.name.is_empty() { &self.model } else { &self.name }
    }
    fn is_bare(&self) -> bool {
        self.body.as_ref().is_some_and(|b| b.on && b.mass > 0.0 && b.desc.shape == "none")
    }
}
impl Stir {
    pub fn heard_by(&self) -> Vec<(u32, u32)> {
        let Stir::Touch { a, b, bodies, .. } = self else { return vec![] };
        let mut all = vec![(*a, *b), (bodies[0], *b), (*b, *a), (bodies[1], *a)];
        all.dedup();
        all.retain(|(who, _)| crate::phys::is_thing(*who));
        all
    }
}

#[cfg(test)]
pub(super) mod tests;

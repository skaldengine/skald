use super::{Entity, NOW, ROUND, STRIDE, Things};
use crate::{
    scene::object::Place,
    world::{
        AttachTo, Bond,
        tree::{Seat, Stage, Stood},
    },
};

const LINKED: u8 = 1;
const STALE: u8 = 2;

#[inline]
pub(super) fn spoil(tie: &mut u8) {
    *tie |= (*tie & LINKED) << 1;
}
pub(super) fn known(e: &Entity) -> u8 {
    if e.bond.linked { LINKED } else { 0 }
}
pub(super) fn fresh(e: &Entity) -> u8 {
    if e.bond.linked { LINKED | STALE } else { 0 }
}
fn bits(p: Place) -> [u32; 10] {
    let ([a, b, c], [d, e, f, g], [h, i, j]) = (p.pos.to_array(), p.rot.to_array(), p.scale.to_array());
    [a, b, c, d, e, f, g, h, i, j].map(f32::to_bits)
}
fn is_free(e: &Entity) -> bool {
    let loose = e.body.as_ref().is_some_and(|b| b.mass > 0.0);
    loose || e.roams || e.char.is_some() || e.boat.is_some() || e.plane.is_some() || e.is_free2()
}

impl Things {
    pub(in crate::world) fn stale(&self, from: usize) -> Option<usize> {
        let rest = self.ties.get(from..)?;
        let blocks = rest.as_chunks::<STRIDE>().0;
        let hit = blocks.iter().position(|c| c.iter().fold(0, |a, t| a | t) & STALE != 0);
        let block = hit.unwrap_or(blocks.len()) * STRIDE;
        rest[block..].iter().position(|t| t & STALE != 0).map(|i| from + block + i)
    }
    pub(in crate::world) fn is_stale(&self, id: u32) -> bool {
        self.at(id).is_some_and(|i| self.ties[i] & STALE != 0)
    }
    pub(in crate::world) fn tie(&mut self, id: u32, change: impl FnOnce(&mut Bond)) {
        let Some(i) = self.at(id) else { return };
        self.ties[i] |= LINKED;
        let mut bond = Bond { linked: true, ..self.all[i].bond };
        change(&mut bond);
        self.bind(i, bond);
    }
    pub(in crate::world) fn restore(&mut self, i: usize, e: Entity) -> Entity {
        self.mark[i] |= NOW | ROUND;
        self.ties[i] = fresh(&e);
        std::mem::replace(&mut self.all[i], e)
    }
    fn bind(&mut self, i: usize, bond: Bond) {
        if self.all[i].bond != bond {
            self.mark[i] |= NOW | ROUND;
            self.all[i].bond = bond;
        }
    }
}
impl Stage for Things {
    fn place(&self, id: u32) -> Place {
        self.at(id).map_or_else(Place::default, |i| self[i].world_place())
    }
    fn put(&mut self, id: u32, place: Place) {
        let Some(i) = self.at(id).filter(|i| bits(self[*i].world_place()) != bits(place)) else { return };
        let e = &mut self[i];
        (e.pos, e.rot, e.scale) = (place.pos, place.rot, place.scale);
    }
    fn is_free(&self, id: u32) -> bool {
        self.at(id).is_some_and(|i| is_free(&self[i]))
    }
    fn socket(&self, id: u32, socket: AttachTo) -> Place {
        let Some(e) = self.at(id).map(|i| &self[i]) else { return Place::default() };
        let own = e.world_place();
        let held = e.char.as_ref().and_then(|c| c.socket(socket, own));
        held.map_or(own, |(pos, rot)| Place { pos, rot, scale: e.scale })
    }
    fn stand(&mut self, id: u32, seat: &Seat) -> Stood {
        let Some(i) = self.at(id) else {
            return Stood { place: seat.carrier.unwrap_or_default(), local: seat.local, visible: true };
        };
        let e = &self.all[i];
        let (own, visible) = (e.world_place(), e.visible);
        let (place, local) = match seat.carrier {
            None => (own, seat.local),
            Some(c) if !seat.fixed && is_free(e) => (own, own.seen_from(c)),
            Some(c) => (c.below(seat.local), seat.local),
        };
        self.ties[i] = if seat.bond.linked { LINKED } else { 0 };
        self.bind(i, seat.bond);
        if bits(place) != bits(own) {
            self.mark[i] |= NOW | ROUND;
            let e = &mut self.all[i];
            (e.pos, e.rot, e.scale) = (place.pos, place.rot, place.scale);
        }
        Stood { place, local, visible }
    }
}

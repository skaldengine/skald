use super::{
    World,
    things::still::{Sort, next},
};
use skald_work::gather;
use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
};

const CHUNK: usize = 4096;

pub(super) type Key = (u64, Option<u32>, u32);
#[derive(Default)]
struct Epoch {
    key: Option<Key>,
    id: u64,
    newest: u64,
    lost: Vec<u32>,
}
#[derive(Default)]
pub struct Slots(Mutex<Epoch>);

pub(super) struct Slot {
    pub at: usize,
    pub stamp: u64,
    there: bool,
    own: bool,
}
pub(super) struct Apart {
    pub ids: Vec<u32>,
    pub changed: Vec<u32>,
}
impl Apart {
    pub fn has(&self, id: u32) -> bool {
        !self.ids.is_empty() && self.ids.binary_search(&id).is_ok()
    }
    fn is_changed(&self, id: u32) -> bool {
        !self.changed.is_empty() && self.changed.binary_search(&id).is_ok()
    }
}
impl Slots {
    pub fn forget(&mut self) {
        *self = Self::default();
    }
}
impl World {
    pub(super) fn slots(&self, mesh: &HashMap<String, u32>, key: Option<Key>, apart: &Apart) -> (Vec<Slot>, u64) {
        let (mut kept, mut own) = (self.slots.0.lock().unwrap_or_else(PoisonError::into_inner), Epoch::default());
        let e = if key.is_some() { &mut *kept } else { &mut own };
        if e.key != key {
            *e = Epoch { key, id: next(), newest: 0, lost: vec![] };
        }
        let (all, old) = (&self.entities, &*e);
        let mut found = gather(all.len(), CHUNK, |r, out| {
            for at in r {
                let Sort::Plain(stamp) = all.sort_at(at) else { continue };
                let id = all.id_at(at);
                let known = stamp != 0 && stamp <= old.newest;
                let there = match known {
                    true => old.lost.is_empty() || old.lost.binary_search(&id).is_err(),
                    false => mesh.contains_key(&all[at].model),
                };
                let stamp = if key.is_none() || apart.is_changed(id) { 0 } else { stamp };
                out.push(Slot { at, stamp, there, own: !apart.has(id) });
            }
        });
        e.lost = found.iter().filter(|s| !s.there).map(|s| all.id_at(s.at)).collect();
        e.newest = next();
        if !e.lost.is_empty() || !apart.ids.is_empty() {
            found.retain(|s| s.there && s.own);
        }
        (found, if key.is_some() { e.id } else { 0 })
    }
}

#[cfg(test)]
mod tests;

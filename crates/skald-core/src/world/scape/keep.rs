//! Was an einer Landschaft im Lauf eines Spiels anders wird, festhalten und zurückholen.
use super::{Scape, trunks::Cell};
use std::collections::{BTreeMap, HashSet};

pub struct Kept {
    felled: HashSet<u64>,
    trunks: BTreeMap<(i32, i32), Cell>,
    next: u32,
    inside: HashSet<usize>,
    ruler: Option<usize>,
    ticks: (u32, u32),
}
impl Scape {
    pub fn keep(&self) -> Kept {
        Kept {
            felled: self.felled.clone(),
            trunks: self.trunks.clone(),
            next: self.next,
            inside: self.inside.clone(),
            ruler: self.ruler,
            ticks: (self.tick, self.region_tick),
        }
    }
    pub fn go_back(&mut self, k: &Kept) {
        (self.felled, self.trunks, self.next) = (k.felled.clone(), k.trunks.clone(), k.next);
        (self.inside, self.ruler) = (k.inside.clone(), k.ruler);
        (self.tick, self.region_tick) = k.ticks;
    }
}

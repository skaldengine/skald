use super::{MOST, casters::Caster};
use std::{
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
};

pub const CALM: u64 = 10;
const SPARE: usize = 1024;

#[derive(Default)]
pub struct Same(u64);
impl Hasher for Same {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.0 = self.0.rotate_left(8) ^ *b as u64);
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = n;
    }
}

struct Known {
    drawn: u8,
    since: u64,
    last: u64,
}
#[derive(Default)]
pub struct Memory {
    known: HashMap<u64, Known, BuildHasherDefault<Same>>,
    turn: u64,
    fresh: bool,
    size: [u32; MOST],
}
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Seen {
    pub gone: [bool; MOST],
    pub waits: [u64; MOST],
}
impl Memory {
    pub fn forget(&mut self) {
        self.known.clear();
        self.size = [0; MOST];
        self.fresh = true;
    }
    pub fn look(&mut self, turn: u64, all: &[Caster]) -> Seen {
        if self.known.len() > all.len() * 2 + SPARE {
            let last = self.turn;
            self.known.retain(|_, k| k.last == last);
        }
        let old = std::mem::replace(&mut self.turn, turn);
        let fresh = std::mem::take(&mut self.fresh);
        let mut hits = [0; MOST];
        let mut waits = [0; MOST];
        for c in all.iter().filter(|c| c.stamp != 0) {
            let start = if fresh { turn - CALM } else { turn };
            let k = self.known.entry(c.stamp).or_insert(Known { drawn: 0, since: start, last: old });
            if k.last == turn {
                continue;
            }
            if k.last != old {
                k.since = turn;
            }
            k.last = turn;
            for (nr, (hits, waits)) in hits.iter_mut().zip(&mut waits).enumerate() {
                if k.drawn >> nr & 1 != 0 {
                    *hits += 1;
                } else if c.near >> nr & 1 != 0 {
                    *waits = (*waits).max(turn - k.since);
                }
            }
        }
        Seen { gone: std::array::from_fn(|nr| hits[nr] < self.size[nr]), waits }
    }
    pub fn draw(&mut self, nr: usize, all: &[Caster]) {
        self.known.values_mut().for_each(|k| k.drawn &= !(1 << nr));
        self.size[nr] = 0;
        for c in all.iter().filter(|c| c.stamp != 0 && c.near >> nr & 1 != 0) {
            let Some(k) = self.known.get_mut(&c.stamp) else { continue };
            if self.turn - k.since >= CALM && k.drawn >> nr & 1 == 0 {
                k.drawn |= 1 << nr;
                self.size[nr] += 1;
            }
        }
    }
    pub fn drawn(&self, c: &Caster) -> u8 {
        if c.stamp == 0 { 0 } else { self.known.get(&c.stamp).map_or(0, |k| k.drawn) }
    }
}

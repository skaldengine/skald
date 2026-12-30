#[cfg(test)]
mod tests;

use super::{
    BLOCK, Seed, ball, largest, next,
    run::{Card, NOTHING, Run},
};
use anyhow::Result;
use glam::Vec3;
use skald_gpu::{Cmd, Gpu};
use std::collections::{BTreeMap, VecDeque};

const PORTION: [usize; 2] = [5000, 1200];
const GROW: f32 = 0.6;
const RIPE: f32 = 4.0;
const UNKNOWN: f32 = 4.0;

#[derive(Clone, Debug)]
pub struct Sort {
    pub model: String,
    pub far: f32,
    pub detail: f32,
    pub wind: bool,
    pub rt: bool,
    pub rt_detail: f32,
    pub grass: bool,
    pub reach: f32,
}
pub struct Bed {
    pub seeds: Vec<Seed>,
    pub(super) balls: Vec<[f32; 4]>,
    pub(super) most: Vec<f32>,
    pub(super) kinds: Vec<u16>,
    counts: Vec<u32>,
    slots: Vec<u32>,
    pub mid: Vec3,
    pub radius: f32,
    pub rt: bool,
    born: f32,
    pub(super) ripe: bool,
    pub version: u64,
}
impl Bed {
    pub(super) fn slots(&self) -> &[u32] {
        &self.slots
    }
    fn measure(&mut self, sizes: &[f32]) {
        self.balls = self.seeds.chunks(BLOCK).map(|s| ball(s, sizes)).collect();
        self.most = self.seeds.chunks(BLOCK).map(largest).collect();
        let all = ball(&self.seeds, sizes);
        (self.mid, self.radius) = (Vec3::from_slice(&all), all[3]);
        self.version = next();
    }
}
#[derive(Default)]
pub struct Soil {
    beds: BTreeMap<u64, Bed>,
    sizes: Vec<f32>,
    free: Vec<u32>,
    pub(super) top: u32,
    open: BTreeMap<u32, Option<(u64, u32)>>,
    round: bool,
    age: u64,
    fars: Vec<f32>,
    pub(super) card: Option<Card>,
    pub(super) clock: f32,
    young: VecDeque<u64>,
    look: f32,
    hurry: bool,
}
impl Soil {
    pub fn new(sorts: &[Sort]) -> Self {
        Self { fars: sorts.iter().map(|s| if s.grass { -s.far } else { s.far }).collect(), ..Default::default() }
    }
    fn far(&self, some: &[Seed]) -> f32 {
        let far = |s: &Seed| self.fars.get(s.kind as usize).copied().unwrap_or(f32::MAX);
        some.iter().map(far).max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0)
    }
    pub fn beds(&self) -> &BTreeMap<u64, Bed> {
        &self.beds
    }
    pub(super) fn age(&self) -> u64 {
        self.age
    }
    pub fn count(&self) -> usize {
        self.beds.values().map(|b| b.seeds.len()).sum()
    }
    pub(super) fn is_there(&self, slot: u32) -> bool {
        !self.open.contains_key(&slot)
    }
    #[cfg(test)]
    pub(super) fn arrived(&mut self) {
        self.open.clear();
    }
    pub fn standing(&self, sorts: usize) -> Vec<u32> {
        let mut all = vec![0; sorts];
        for (k, n) in self.beds.values().flat_map(|b| b.kinds.iter().zip(&b.counts)) {
            all.get_mut(*k as usize).into_iter().for_each(|a| *a += n);
        }
        all
    }
    pub fn blocks(&self) -> usize {
        self.top as usize - self.free.len()
    }
    pub fn grow(&mut self, dt: f32) {
        self.clock += dt;
        if self.young.is_empty() || self.clock < self.look {
            return;
        }
        self.look = self.clock + 1.0 / RIPE;
        while let Some(k) = self.young.front() {
            if let Some(b) = self.beds.get_mut(k) {
                if b.born + GROW > self.clock {
                    break;
                }
                b.ripe = true;
                self.age = next();
            }
            self.young.pop_front();
        }
    }
    pub fn resize(&mut self, sizes: impl Iterator<Item = Option<f32>>) {
        let new: Vec<f32> = sizes.map(|s| s.unwrap_or(UNKNOWN)).collect();
        if new == self.sizes {
            return;
        }
        (self.sizes, self.age) = (new, next());
        self.beds.values_mut().for_each(|b| b.measure(&self.sizes));
        self.round = true;
    }
    fn rounds(&self) -> Vec<[f32; 4]> {
        let mut all = vec![NOTHING; self.top as usize];
        for b in self.beds.values() {
            b.slots.iter().zip(&b.balls).for_each(|(s, ball)| all[*s as usize] = *ball);
        }
        self.open.keys().for_each(|s| all[*s as usize] = NOTHING);
        all
    }
    pub fn put(&mut self, key: u64, seeds: Vec<Seed>, rt: bool, late: bool) {
        self.take(key);
        if seeds.is_empty() {
            return;
        }
        let mut kinds: Vec<u16> = seeds.iter().map(|s| s.kind).collect();
        kinds.sort_unstable();
        let counts = kinds.chunk_by(|a, b| a == b).map(|k| k.len() as u32).collect();
        kinds.dedup();
        let (balls, most, slots) = (vec![], vec![], vec![]);
        let (mid, born) = (Vec3::ZERO, if late { self.clock } else { -1e6 });
        let mut b =
            Bed { seeds, balls, most, kinds, counts, slots, mid, radius: 0.0, rt, born, ripe: !late, version: 0 };
        b.measure(&self.sizes);
        for i in 0..b.balls.len() as u32 {
            let slot = self.free.pop().unwrap_or_else(|| {
                self.top += 1;
                self.top - 1
            });
            b.slots.push(slot);
            self.open.insert(slot, Some((key, i)));
        }
        self.beds.insert(key, b);
        if late {
            self.young.push_back(key);
        } else {
            (self.age, self.hurry) = (next(), true);
        }
    }
    pub fn take(&mut self, key: u64) {
        let Some(b) = self.beds.remove(&key) else { return };
        self.open.extend(b.slots.iter().map(|s| (*s, None)));
        self.free.extend(b.slots);
        if b.rt && b.ripe {
            self.age = next();
        }
    }
    pub fn weed(&mut self, key: u64, grows: impl Fn(&Seed) -> bool) {
        let Some(b) = self.beds.get_mut(&key) else { return };
        let mut new = false;
        for (i, some) in b.seeds.chunks_mut(BLOCK).enumerate() {
            let mut other = false;
            for s in some {
                if grows(s) != (s.scale > 0.0) {
                    (s.scale, other) = (-s.scale, true);
                }
            }
            if other {
                self.open.insert(b.slots[i], Some((key, i as u32)));
                new = true;
            }
        }
        if new {
            b.version = next();
            self.age = b.version;
        }
    }
    pub(super) fn follow(&mut self, cmd: &Cmd, gpu: &Gpu) -> Result<()> {
        if self.card.as_ref().is_none_or(|c| c.room < self.top) {
            self.card = Some(Card::new(cmd, gpu, self.card.take(), self.top)?);
        }
        let Some(card) = &self.card else { return Ok(()) };
        if self.open.is_empty() && !self.round {
            return Ok(());
        }
        cmd.barrier();
        if std::mem::take(&mut self.round) {
            cmd.upload(&card.balls, 0, &self.rounds());
            cmd.barrier();
        }
        let mut run = Run::default();
        let mut left = PORTION[!self.hurry as usize];
        while left > 0 {
            let Some((slot, what)) = self.open.pop_first() else { break };
            let block = what.and_then(|(k, i)| {
                let (b, i) = (self.beds.get(&k)?, i as usize);
                let some = &b.seeds[i * BLOCK..b.seeds.len().min((i + 1) * BLOCK)];
                Some((some, b.balls[i], [self.far(some), b.born]))
            });
            left -= block.is_some() as usize;
            run.push(cmd, card, slot, block);
        }
        run.write(cmd, card);
        cmd.barrier();
        self.hurry &= !self.open.is_empty();
        Ok(())
    }
}

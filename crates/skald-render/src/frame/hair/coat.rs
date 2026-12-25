use super::{
    gpu::{BEND, STRAND},
    plan::{self, SEGS},
};
use crate::{GpuMesh, GroomDesc, gpu_types::GroomGpu};
use anyhow::Result;
use skald_gpu::{Buffer, Gpu};
use std::collections::BTreeMap;

const PAIRS: u32 = 16 << 20;
const KEEP: u64 = 600;

pub struct Coat {
    key: (u64, u32),
    groom: GroomDesc,
    pub gpu: GroomGpu,
    pub strands: Buffer,
    pub spots: Buffer,
    pub sums: Vec<f32>,
    pub tris: u32,
    pub ball: [f32; 4],
    pub open: f32,
    pub grown: u32,
    pub guides: u32,
    pub bound: u32,
    used: u64,
}
struct Seat {
    bends: Buffer,
    guides: u32,
    mesh: u64,
    used: u64,
}
#[derive(Default, Debug, PartialEq)]
pub struct Growth {
    pub seed: bool,
    pub bind: Option<[u32; 2]>,
}
#[derive(Default)]
pub struct Wardrobe {
    coats: Vec<Coat>,
    seats: BTreeMap<(u32, u32), Seat>,
    bald: Vec<((u64, u32), GroomDesc)>,
}

impl Wardrobe {
    pub fn clear(&mut self) {
        self.coats.clear();
        self.seats.clear();
        self.bald.clear();
    }
    pub fn tidy(&mut self, turn: u64) {
        self.coats.retain(|c| c.used + KEEP > turn);
        self.seats.retain(|_, s| s.used + KEEP > turn);
    }
    pub fn coat(&self, k: usize) -> &Coat {
        &self.coats[k]
    }
    pub fn find(&mut self, gpu: &Gpu, m: &GpuMesh, slot: u32, g: &GroomDesc, turn: u64) -> Result<Option<usize>> {
        let key = (m.key, slot);
        if let Some(k) = self.coats.iter().position(|c| c.key == key && c.groom == *g) {
            self.coats[k].used = turn;
            return Ok(Some(k));
        }
        if self.bald.iter().any(|b| b.0 == key && b.1 == *g) {
            return Ok(None);
        }
        let lot = m.turf.lot(slot, g);
        if lot.area <= 0.0 {
            self.bald.push((key, g.clone()));
            return Ok(None);
        }
        let (grown, more) = plan::grown(g, lot.area);
        let guides = plan::guides(grown, lot.area);
        self.coats.push(Coat {
            key,
            groom: g.clone(),
            gpu: g.gpu(more),
            strands: gpu.gpu_buffer("hair strands", grown as u64 * STRAND)?,
            spots: gpu.gpu_buffer("hair guides", guides as u64 * 16)?,
            tris: lot.sums.len() as u32,
            ball: lot.ball,
            open: lot.open,
            sums: lot.sums,
            grown,
            guides,
            bound: 0,
            used: turn,
        });
        Ok(Some(self.coats.len() - 1))
    }
    pub fn grow(&mut self, k: usize, live: bool) -> Growth {
        let c = &mut self.coats[k];
        let seed = !c.sums.is_empty();
        let from = c.bound;
        c.bound = next(from, c.grown, c.guides, live);
        Growth { seed, bind: (c.bound > from).then(|| [from, c.bound - from]) }
    }
    pub fn planted(&mut self, k: usize) -> Vec<f32> {
        std::mem::take(&mut self.coats[k].sums)
    }
    pub fn seat(
        &mut self,
        gpu: &Gpu,
        (skin, slot): (u32, u32),
        (mesh, guides): (u64, u32),
        turn: u64,
    ) -> Result<(u64, bool)> {
        let old = self.seats.get(&(skin, slot)).filter(|s| s.guides == guides);
        let fresh = old.is_none_or(|s| s.mesh != mesh || s.used + 1 != turn);
        if old.is_none() {
            let bends = gpu.gpu_buffer("hair motion", guides as u64 * (SEGS as u64 + 1) * BEND)?;
            self.seats.insert((skin, slot), Seat { bends, guides, mesh, used: 0 });
        }
        let s = self.seats.get_mut(&(skin, slot)).unwrap();
        (s.used, s.mesh) = (turn, mesh);
        Ok((s.bends.addr, fresh))
    }
}
fn next(bound: u32, grown: u32, guides: u32, live: bool) -> u32 {
    if live { bound.saturating_add((PAIRS / guides.max(1)).next_multiple_of(64)).min(grown) } else { grown }
}

#[test]
fn a_coat_fills_up_over_a_few_frames_only_while_playing() {
    assert_eq!(next(0, 300_000, 1024, false), 300_000);
    let (mut n, mut frames) = (0, 0);
    while n < 300_000 {
        let was = n;
        n = next(n, 300_000, 1024, true);
        assert!(n > was && (n - was) as u64 * 1024 <= PAIRS as u64 + 64 * 1024);
        frames += 1;
    }
    assert!((10..40).contains(&frames), "{frames}");
    assert_eq!(next(0, 900, 32, true), 900);
}

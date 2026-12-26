use crate::frame::sieve::*;
use anyhow::Result;
use skald_gpu::{Buffer, Cmd, FRAMES, Gpu, gpu_location_readback};

pub(super) const NODES: u32 = 1 << 17;
pub(super) const CLUSTERS: u32 = 1 << 18;
pub(super) const SOLID: u32 = CLUSTERS / 8 * 5;
pub(super) const FEW: u32 = 1 << 17;
pub(super) const FAR: u32 = 1 << 16;
pub(super) const Q_FEW: u64 = 42;
pub(super) const PAGES: u32 = 1 << 18;
pub(super) const ANSWERS: u32 = 1 << 15;
pub(super) const COUNTERS: u32 = 64;
pub(super) const ORDERS: u64 = 64;
pub(super) const AT_ANSWERS: u32 = COUNTERS + NODES * 7 + CLUSTERS * 4 + PAGES * 2;
const WORDS: u32 = AT_ANSWERS + ANSWERS * 2;

pub struct Lists {
    pub(in crate::frame) work: Buffer,
    pub(super) visible: Buffer,
    pub(super) orders: Buffer,
    back: Vec<Buffer>,
    fresh: bool,
}
impl Lists {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        let size = (COUNTERS + ANSWERS * 2) as u64 * 4;
        let back = |_| gpu.buffer("raster answers", size, gpu_location_readback());
        Ok(Self {
            work: gpu.gpu_buffer("raster work", WORDS as u64 * 4)?,
            visible: gpu.gpu_buffer("raster visible", (CLUSTERS + FEW + FAR) as u64 * 8)?,
            orders: gpu.gpu_buffer("raster orders", ORDERS * QUEUE)?,
            back: (0..FRAMES).map(back).collect::<Result<_>>()?,
            fresh: true,
        })
    }
    pub(super) fn begin(&mut self, cmd: &Cmd) {
        cmd.barrier();
        if std::mem::take(&mut self.fresh) {
            cmd.fill(&self.work, 0, self.work.size, 0);
            cmd.barrier();
        }
    }
    pub(super) fn copy_back(&self, cmd: &Cmd, n: u64) {
        let (to, counters) = (&self.back[place(n)], COUNTERS as u64 * 4);
        cmd.copy_buffer(&self.work, 0, to, 0, counters);
        cmd.copy_buffer(&self.work, AT_ANSWERS as u64 * 4, to, counters, ANSWERS as u64 * 8);
    }
    fn words(&self, n: u64) -> &[u32] {
        &bytemuck::cast_slice::<u8, u32>(self.back[place(n)].read())[..(COUNTERS + ANSWERS * 2) as usize]
    }
    pub fn counts(&self, n: u64) -> Counts {
        counts(&self.words(n)[..COUNTERS as usize])
    }
    pub fn answers(&self, n: u64) -> &[[u32; 2]] {
        let (counters, all) = self.words(n).split_at(COUNTERS as usize);
        &bytemuck::cast_slice::<u32, [u32; 2]>(all)[..counters[Q_PAGES as usize].min(ANSWERS) as usize]
    }
}
fn place(n: u64) -> usize {
    (n % FRAMES as u64) as usize
}

pub(super) fn counts(counters: &[u32]) -> Counts {
    let q = |k: u64| counters[k as usize];
    let part = |n: u32, of: u32| n as f32 / of as f32;
    let [solid, cut, few] = [Q_SOLID, Q_CUT, Q_FEW].map(|k| q(k) + q(k + 1));
    let nodes = (0..16).map(|k| q(Q_NODES + k)).chain([q(Q_LATE_NODES), q(Q_LATE_THINGS)]).max();
    let clusters = [q(Q_CLUSTERS), q(Q_CLUSTERS + 1), q(Q_RETRY)].into_iter().max();
    let load = [
        part(solid, SOLID),
        part(cut, CLUSTERS - SOLID),
        part(few, FEW),
        part(q(Q_PORTRAIT), FAR),
        part(nodes.unwrap_or(0), NODES),
        part(clusters.unwrap_or(0), CLUSTERS),
    ];
    Counts {
        clusters: solid + cut + few,
        tris: q(Q_TRIS),
        load: load.into_iter().fold(0.0, f32::max),
        copies: q(Q_ROWS),
        leaving: q(Q_LEAVING),
        cards: q(Q_PORTRAIT),
    }
}

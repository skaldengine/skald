use super::plan::S_TRIS;
use anyhow::Result;
use skald_gpu::{Buffer, Cmd, FRAMES, Gpu, gpu_location_readback};

pub const SIGHTS: usize = 16;
pub const COUNTERS: u32 = 64;
pub const NODES: u32 = 1 << 16;
pub const CLUSTERS: u32 = 1 << 16;
pub const ROOM: u32 = 1 << 14;
pub const ORDERS: u64 = 48;
const WORDS: u32 = COUNTERS + NODES * 4 + CLUSTERS * 2;

pub struct Lists {
    pub work: Buffer,
    pub visible: Buffer,
    pub orders: Buffer,
    back: Vec<Buffer>,
    who: Vec<Vec<usize>>,
}
impl Lists {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        let back = |_| gpu.buffer("shadow answers", COUNTERS as u64 * 4, gpu_location_readback());
        Ok(Self {
            work: gpu.gpu_buffer("shadow work", WORDS as u64 * 4)?,
            visible: gpu.gpu_buffer("shadow visible", SIGHTS as u64 * ROOM as u64 * 8)?,
            orders: gpu.gpu_buffer("shadow orders", ORDERS * super::plan::ORDER)?,
            back: (0..FRAMES).map(back).collect::<Result<_>>()?,
            who: vec![vec![]; FRAMES],
        })
    }
    pub fn copy_back(&mut self, cmd: &Cmd, n: u64, who: Vec<usize>) {
        let at = (n % FRAMES as u64) as usize;
        cmd.copy_buffer(&self.work, 0, &self.back[at], 0, COUNTERS as u64 * 4);
        self.who[at] = who;
    }
    pub fn triangles(&mut self, n: u64) -> Vec<(usize, u32)> {
        let at = (n % FRAMES as u64) as usize;
        let words: &[u32] = bytemuck::cast_slice(self.back[at].read());
        let who = std::mem::take(&mut self.who[at]);
        who.into_iter().zip(&words[S_TRIS as usize..]).map(|(slot, n)| (slot, *n)).collect()
    }
}

pub fn rougher(r: f32, n: u32, most: u32) -> f32 {
    match n {
        n if n > most => (r * 1.25).min(16.0),
        n if n < most / 2 => (r / 1.1).max(1.0),
        _ => r,
    }
}

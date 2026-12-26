use crate::{EffectBatch, EffectHome, EffectsView, Instance, MAX_INST, res::GpuMesh};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use skald_gpu::{Buffer, Cmd, Gpu};

pub const MOST: u32 = 1 << 18;
const EVENTS: u64 = 4096;
pub const BINS: u64 = 1024;
pub const STEP: u64 = 16;
pub const CHILDREN: u64 = 32;
pub const DRAW: u64 = 48;
pub const SHOW: u64 = 64;
pub const BANDS: u64 = 80;
pub const COUNTS: u64 = 96;
pub const SHADE: u64 = 3 * 64 * 64 * 64 * 4;
const TRAILS: u64 = 4096;
const TRAIL: u64 = 16 + 16 * 16;

pub struct Pool {
    pub parts: Buffer,
    pub lists: Buffer,
    pub count: Buffer,
    pub events: Buffer,
    trails: Buffer,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct World {
    models: u64,
    homes: u64,
    gusts: u64,
    trails: u64,
    trailing: u64,
    flows: u64,
    gusts_n: u32,
    flows_n: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct HomeGpu {
    pos: [f32; 3],
    scale: f32,
    rot: [f32; 4],
    last: [f32; 3],
    pad: u32,
    last_rot: [f32; 4],
}
impl Pool {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        let n = MOST as u64;
        Ok(Self {
            parts: gpu.gpu_buffer("effects", n * 80)?,
            lists: gpu.gpu_buffer("effect lists", n * 4 * 4 + SHADE)?,
            count: gpu.gpu_buffer("effect counts", COUNTS + BINS * 4)?,
            events: gpu.gpu_buffer("effect events", EVENTS * 32)?,
            trails: gpu.gpu_buffer("effect trails", TRAILS * (TRAIL + 4))?,
        })
    }
    pub fn world(&self, cmd: &Cmd, e: &EffectsView, homes: &[HomeGpu], (flows, flows_n): (u64, u32)) -> u64 {
        fn list<T: Pod>(cmd: &Cmd, v: &[T]) -> u64 {
            if v.is_empty() { cmd.data(&[T::zeroed()]) } else { cmd.data(v) }
        }
        let gusts_n = e.gusts.len() as u32;
        let (models, homes, gusts) = (list(cmd, &e.models), list(cmd, homes), list(cmd, &e.gusts));
        cmd.data(&[World { models, homes, gusts, gusts_n, flows, flows_n, ..self.bands() }])
    }
    pub fn seen(&self, cmd: &Cmd) -> u64 {
        cmd.data(&[self.bands()])
    }
    fn bands(&self) -> World {
        let trails = self.trails.addr;
        World { trails, trailing: trails + TRAILS * TRAIL, ..Zeroable::zeroed() }
    }
}

#[derive(Default)]
pub struct Homes(Vec<EffectHome>);
impl Homes {
    pub fn shift(&mut self, by: Vec3) {
        self.0.iter_mut().for_each(|h| h.pos += by);
    }
    pub fn table(&mut self, now: &[EffectHome]) -> Vec<HomeGpu> {
        let one = |(i, h): (usize, &EffectHome)| {
            let old = self.0.get(i).filter(|o| o.nr == h.nr).unwrap_or(h);
            HomeGpu {
                pos: h.pos.into(),
                scale: h.scale,
                rot: h.rot.into(),
                last: old.pos.into(),
                pad: 0,
                last_rot: old.rot.into(),
            }
        };
        let all = now.iter().enumerate().map(one).collect();
        self.0.clear();
        self.0.extend_from_slice(now);
        all
    }
}

fn first_points(m: &GpuMesh) -> u32 {
    (m.vertex_count / 8).max(m.vertex_count.min(64))
}
pub fn counted(new: &[EffectBatch], things: &[Instance], meshes: &[GpuMesh], light: bool) -> (Vec<EffectBatch>, u32) {
    let size = |m: &GpuMesh| if light { first_points(m) } else { m.rt_all };
    let mut n = 0;
    let mut all = new.to_vec();
    for b in &mut all {
        if b.thing > 0 {
            match things.get(b.thing as usize - 1).filter(|_| b.thing <= MAX_INST) {
                Some(i) => b.tris = meshes.get(i.mesh as usize).map_or(0, size),
                None => b.count = 0,
            }
        }
        b.count = b.count.min(MOST - n);
        b.first = n;
        n += b.count;
    }
    (all, n)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_flood_of_particles_ends_where_the_pool_does() {
        let b = |count| EffectBatch { count, ..Zeroable::zeroed() };
        let (all, n) = counted(&[b(7), b(u32::MAX), b(5)], &[], &[], false);
        assert_eq!((all[1].first, all[1].count, all[2].count, n), (7, MOST - 7, 0, MOST));
    }
    #[test]
    fn a_new_source_does_not_come_from_where_another_was() {
        let mut h = Homes::default();
        let at = |nr, x| EffectHome { nr, pos: Vec3::X * x, ..Default::default() };
        assert_eq!(h.table(&[at(1, 1.0)])[0].last[0], 1.0);
        assert_eq!(h.table(&[at(1, 3.0)])[0].last[0], 1.0);
        h.shift(Vec3::X * 10.0);
        assert_eq!(h.table(&[at(1, 14.0)])[0].last[0], 13.0);
        assert_eq!(h.table(&[at(2, 5.0)])[0].last[0], 5.0);
    }
}

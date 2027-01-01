mod bake;
mod budget;
mod draw;
pub(super) mod drawn;
mod refused;
mod wish;

pub use draw::Pipes;
pub use drawn::Drawer;
pub use refused::Unpictured;

use super::{T_FAR, eye::Eye};
use crate::{
    Renderer, View,
    gpu_types::FrameGpu,
    res::{GpuMesh, Resources},
};
use anyhow::Result;
use budget::Budget;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use skald_gpu::{Accel, Buffer, Cmd, Gpu, Image, ImageDesc, Pipelines, vk};

const SIDE: u32 = 8;
const EDGE: u32 = 80;
const WHOLE: u32 = SIDE * SIDE;
const MIPS: u32 = 5;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct PortraitGpu {
    ball: [f32; 4],
    low: [f32; 4],
    high: [f32; 4],
    color: u32,
    shape: u32,
    inner: u32,
    material: u32,
}

struct Sheet {
    mesh: u32,
    key: u64,
    images: [Image; 3],
    gpu: PortraitGpu,
    used: u64,
    since: u64,
    parts: Vec<(u32, u32)>,
    done: u32,
    shown: bool,
    settled: bool,
    looks: u32,
    arrived: u64,
    turns: u32,
}
struct Job {
    sheet: usize,
    first: u32,
    count: u32,
}

#[derive(Clone, Copy, Default)]
pub struct Far {
    pub at: u64,
    pub px: f32,
    pub lit: f32,
}

#[derive(Default)]
pub struct Portraits {
    sheets: Vec<Sheet>,
    jobs: Vec<Job>,
    asked: Vec<(u32, u64)>,
    moves: u64,
    world: Option<(Accel, Buffer)>,
    pub budget: Budget,
    off: bool,
    light: bool,
    stand: u64,
    pub taken: u64,
}
impl Renderer {
    pub(super) fn far_trees(&mut self, v: &View, eye: &Eye, now: u64) -> Result<()> {
        let shared = self.is_shared();
        let p = &mut self.portraits;
        (p.off, p.light) = (self.tests & T_FAR != 0, self.passes.rays.is_none());
        if p.off {
            p.jobs.clear();
            return Ok(());
        }
        if self.live && !shared && (v.growth.is_some() || p.is_used()) {
            let scene = [(eye.res.x * eye.res.y) as u32, p.sheets.iter().filter(|s| s.shown).count() as u32];
            p.budget.step(&self.gpu.timings.lock(), self.quality.masses_ms, v.dt, scene);
        }
        p.wish(&mut self.res, v, eye, now, !self.live)?;
        if !p.is_used() {
            return Ok(());
        }
        let (near, light) = (self.passes.rays.as_ref(), self.passes.raster.as_ref());
        let solid = near.map(|r| r.geometry.far.pipes()).into_iter().flatten();
        let all = solid.chain(light.map(|r| r.wanted_far()).into_iter().flatten());
        self.pipelines.wake(|| "distant trees".into(), all)
    }
    pub fn plants_left(&self) -> f32 {
        self.portraits.budget.plants()
    }
    pub fn tree_detail(&self) -> f32 {
        self.portraits.budget.detail()
    }
    pub fn eased(&self) -> [[f32; 2]; 3] {
        self.portraits.budget.state()
    }
    pub fn grass_near(&self) -> f32 {
        if self.gpu.draws_with_rays() { 0.0 } else { self.quality.grass }
    }
}
impl Portraits {
    pub fn is_used(&self) -> bool {
        !self.sheets.is_empty()
    }
    pub fn index(&self, res: &Resources, mesh: u32) -> u32 {
        if self.off {
            return u32::MAX;
        }
        let key = res.meshes[mesh as usize].key;
        let ends = |k: usize| self.jobs.iter().any(|j| j.sheet == k && j.first + j.count == WHOLE);
        let k = self.sheets.iter().position(|s| (s.mesh, s.key) == (mesh, key));
        k.filter(|k| self.sheets[*k].shown || ends(*k)).map_or(u32::MAX, |k| k as u32)
    }
    pub fn far(&self, cmd: &Cmd, lit: f32) -> Far {
        if self.off || !self.sheets.iter().enumerate().any(|(k, s)| s.shown || self.jobs.iter().any(|j| j.sheet == k)) {
            return Far::default();
        }
        let all: Vec<PortraitGpu> = self.sheets.iter().map(|s| s.gpu).collect();
        Far { at: cmd.data(&all), px: self.budget.px(), lit }
    }
    pub fn record(&mut self, cmd: &mut Cmd, pl: &Pipelines, p: &Pipes, res: &Resources, data: &FrameGpu) -> Result<()> {
        let jobs = std::mem::take(&mut self.jobs);
        if jobs.is_empty() {
            return Ok(());
        }
        let world = match self.world.take() {
            Some(w) => w,
            None => bake::world(&cmd.gpu)?,
        };
        cmd.scope("portraits", |cmd| {
            for j in &jobs {
                bake::record(cmd, pl.get(p.bake), &world, res, &self.sheets[j.sheet], j, data);
                self.sheets[j.sheet].count(j);
            }
        });
        self.world = Some(world);
        Ok(())
    }
}
fn around(m: &GpuMesh) -> [Vec3; 2] {
    let parts = m.model.iter().flat_map(|m| &m.parts);
    parts.fold([m.min, m.max], |[low, high], p| [low.min(p.min.into()), high.max(p.max.into())])
}
impl Sheet {
    fn new(gpu: &Gpu, res: &Resources, mesh: u32, now: u64, light: bool) -> Result<Self> {
        use vk::Format as F;
        let edge = SIDE * EDGE;
        let image = |name, format| gpu.image(&ImageDesc::d2(name, format, edge, edge).mips(MIPS).storage());
        let images = [
            image("portrait colour", if light { F::R16G16B16A16_SFLOAT } else { F::R8G8B8A8_SRGB })?,
            image("portrait shape", F::R8G8B8A8_UNORM)?,
            image("portrait inside", F::R8G8B8A8_UNORM)?,
        ];
        let m = &res.meshes[mesh as usize];
        let [color, shape, inner] = [0, 1, 2].map(|k: usize| images[k].tex);
        let [low, high] = around(m).map(|p| (p - m.center).extend(0.0).into());
        let gpu = PortraitGpu { ball: m.gpu.sphere, low, high, color, shape, inner, material: res.leaves(m) };
        let looks = res.looks();
        Ok(Self {
            mesh,
            key: m.key,
            images,
            gpu,
            used: now,
            since: now,
            parts: vec![],
            done: 0,
            shown: false,
            settled: false,
            looks,
            arrived: 0,
            turns: 0,
        })
    }
    fn count(&mut self, j: &Job) {
        self.done = j.first + j.count;
        self.shown |= self.done == WHOLE;
    }
}

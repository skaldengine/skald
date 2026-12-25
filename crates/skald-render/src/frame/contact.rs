use super::Ctx;
use crate::{ContactGpu, Env};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

const SIZE: [f32; 2] = [64.0, 256.0];
const CELLS: u32 = 512;

pub struct Contact {
    pipe: Pipe,
    img: Option<[[Image; 3]; 2]>,
    at: Option<Vec2>,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    dst: [u32; 3],
    n: u32,
    size: f32,
    all: u32,
    old: [f32; 2],
    now: [f32; 2],
}
impl Contact {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("contact_trace.slang", "contact_trace"), img: None, at: None }
    }
    pub fn prepare(&mut self, gpu: &Gpu, e: &Env) -> Result<()> {
        if e.contact.is_none() || self.img.is_some() {
            return Ok(());
        }
        let mk = |name, form| gpu.image(&ImageDesc::d2(name, form, CELLS, CELLS).storage());
        let set = || {
            anyhow::Ok([
                mk("ground height", vk::Format::R32G32_SFLOAT)?,
                mk("ground layers", vk::Format::R8G8B8A8_UNORM)?,
                mk("ground tilt", vk::Format::R8G8B8A8_UNORM)?,
            ])
        };
        self.img = Some([set()?, set()?]);
        self.at = None;
        Ok(())
    }
    pub fn shift(&mut self) {
        self.at = None;
    }
    pub fn data(&self, e: &Env) -> Option<ContactGpu> {
        let i = self.img.as_ref()?;
        Some(e.contact.as_ref()?.gpu(i.each_ref().map(|m| m.each_ref().map(|i| i.tex)), SIZE))
    }
    pub fn record(&mut self, cmd: &Cmd, x: &Ctx) {
        let Some(img) = self.img.as_ref().filter(|_| x.v.env.contact.is_some()) else {
            self.at = None;
            return;
        };
        let now = Vec2::new(x.v.cam.pos.x, x.v.cam.pos.z);
        let old = self.at.filter(|_| !x.v.cut);
        for (m, size) in img.iter().zip(SIZE) {
            let all = m.each_ref();
            cmd.storage(&all);
            let q = Push {
                f: x.f,
                dst: all.map(|i| i.rw[0]),
                n: CELLS,
                size,
                all: old.is_none() as u32,
                old: old.unwrap_or(now).into(),
                now: now.into(),
            };
            cmd.dispatch_px(x.pl.get(self.pipe), &q, CELLS, CELLS);
            cmd.sampled(&all);
        }
        self.at = Some(now);
    }
}

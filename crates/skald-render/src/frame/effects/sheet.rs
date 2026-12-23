//! Bogen mit 8 Rauchballen in je 8 Stufen der Auflösung. Entsteht einmal auf der Karte, vor dem ersten Bild mit
//! Teilchen, siehe shaders/effect_bake.slang.
use super::super::{Ctx, mips::mips, pipes::F16};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

const TILE: u32 = 128;
const VOL: u32 = 64;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    vol_out: u32,
    vol: u32,
    a: u32,
    b: u32,
    kind: u32,
    phase: u32,
}
pub struct Sheet {
    shape: Pipe,
    light: Pipe,
    pub a: Image,
    pub b: Image,
    /// Arbeitsplatz, danach überflüssig
    vol: Option<Image>,
}
impl Sheet {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let sheet = |n| {
            let d = ImageDesc::d2(n, vk::Format::R8G8B8A8_UNORM, TILE * 8, TILE * 8);
            gpu.image(&d.mips(5).storage())
        };
        Ok(Self {
            shape: pl.compute("effect_bake.slang", "puff_shape"),
            light: pl.compute("effect_bake.slang", "puff_light"),
            a: sheet("smoke a")?,
            b: sheet("smoke b")?,
            vol: Some(gpu.image(&ImageDesc::d3("puff", F16, VOL, VOL, VOL).storage())?),
        })
    }
    pub fn record(&mut self, cmd: &Cmd, x: &Ctx) {
        let Some(vol) = self.vol.take() else { return };
        cmd.storage(&[&self.a, &self.b]);
        for i in 0..64 {
            let (kind, phase) = (i / 8, i % 8);
            let p = Push { f: x.f, vol_out: vol.rw[0], vol: vol.tex, a: self.a.rw[0], b: self.b.rw[0], kind, phase };
            cmd.storage(&[&vol]);
            cmd.dispatch(x.pl.get(self.shape), &p, [VOL / 4; 3]);
            cmd.sampled(&[&vol]);
            cmd.dispatch_px(x.pl.get(self.light), &p, TILE, TILE);
        }
        for i in [&self.a, &self.b] {
            mips(cmd, i);
        }
        cmd.sampled(&[&self.a, &self.b]);
        cmd.gpu.destroy_image(vol);
    }
}

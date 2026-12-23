//! Messen, wie sich eine Figur vom Hintergrund abhebt. Das Ergebnis kommt immer gleich viele Bilder später zurück.
use super::{FILE, Push, size};
use crate::frame::Ctx;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Buffer, Cmd, FRAMES, Gpu, Image, Pipe, Pipelines, gpu_location_readback};

/// Gegenstück: `Probe` in shaders/develop_types.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ProbeGpu {
    foot: [f32; 3],
    radius: f32,
    head: [f32; 3],
    id: f32,
    out: u64,
}
pub struct Meter {
    pipe: Pipe,
    out: Vec<Buffer>,
}
impl Meter {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let out = (0..FRAMES).map(|_| gpu.buffer("probe", 16, gpu_location_readback())).collect::<Result<_>>()?;
        Ok(Self { pipe: pl.compute(FILE, "probe"), out })
    }
    /// Ergebnis des letzten fertigen Bildes: Nummer der Figur und Blendenstufen, um die sie heller ist
    pub fn read(&self, n: u64) -> Option<(u32, f32)> {
        let v: &[f32] = bytemuck::cast_slice(&self.out[(n % FRAMES as u64) as usize].read()[..16]);
        (v[1] > 0.0).then(|| (v[3] as u32, v[0]))
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, base: &Push, src: &Image, n: u64) {
        let out = &self.out[(n % FRAMES as u64) as usize];
        let Some(p) = &x.v.probe else {
            return cmd.fill(out, 0, 16, 0);
        };
        let (foot, head) = (p.foot.into(), p.head.into());
        let q = ProbeGpu { foot, radius: p.radius, head, id: p.id as f32, out: out.addr };
        let q = Push { src: src.tex, src_size: size(src), probe: cmd.data(&[q]), ..*base };
        cmd.dispatch(x.pl.get(self.pipe), &q, [1, 1, 1]);
    }
}

//! Licht in der Ebene: Rundblick jeder Lampe, dann ihr Licht in drei Bilder. Die Kosten hängen an der Zahl der Lampen und
//! nicht daran, wie viele Bilder übereinanderliegen.
use super::Ctx;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_draw::{Blend, Draw, Format, Go, Pass, Plan, Step, Target};
use skald_gpu::{Bound, Buffer, Cmd, Gpu, Pipelines, Steps};

#[cfg(test)]
mod tests;

/// Wie `RAYS` in flat_types.slang
const RAYS: u32 = 2048;
/// So viele Lampen brennen höchstens zugleich im Bild
pub const MAX_GLIMS: usize = 256;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LightValues {
    lamps: u32,
    edges: u32,
}
pub struct Light {
    steps: Steps,
    depth: Buffer,
}
fn pass() -> Result<Pass> {
    let file = "flat_light.slang";
    let mut p = Plan::new::<LightValues>("flat light");
    let (scene, lamps, walls) = (p.buffer("scene"), p.buffer("lamps"), p.buffer("walls"));
    let (solid, depth) = (p.buffer("solid"), p.buffer("shadows"));
    let mask = p.image("mask", Format::R8);
    let light = ["front", "side", "up"].map(|n| p.image(n, Format::Rgba16F));
    let empty = |image| Target { image, clear: Some([0.0; 4]) };
    p.step(Step::compute(file, "clear", [64, 1, 1]).writes(&[depth]));
    p.step(Step::compute(file, "cast", [32, 1, 1]).reads(&[scene, lamps, walls]).writes(&[depth]));
    let draw = Draw::new("flat solid", file, ["solid_vs", "solid_fs"]).blend(Blend::Premul);
    p.step(Step::raster(&[empty(mask)], None, &[draw]).reads(&[scene, solid]));
    let draw = Draw::new("flat lamp", file, ["lamp_vs", "lamp_fs"]).blend(Blend::Add);
    p.step(Step::raster(&light.map(empty), None, &[draw]).reads(&[scene, lamps, depth, mask]));
    p.done()
}
fn jobs(lamps: u32, edges: u32, corners: u32) -> [(Go, LightValues); 4] {
    let when = |on: bool, points| if on { Go::Over(points) } else { Go::Skip };
    [
        when(lamps > 0, [lamps * RAYS, 1, 1]),
        when(lamps > 0 && edges > 0, [edges, lamps, 1]),
        Go::Draw { corners, copies: 1 },
        Go::Draw { corners: 6, copies: lamps },
    ]
    .map(|go| (go, LightValues { lamps, edges }))
}
impl Light {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        Ok(Self {
            steps: Steps::new(pl, pass()?),
            depth: gpu.gpu_buffer("flat shadows", (MAX_GLIMS as u32 * RAYS * 4) as u64)?,
        })
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx) {
        let (w, t) = (x.w, x.t);
        let glims = &w.glims[..w.glims.len().min(MAX_GLIMS)];
        let [a, b, c] = &t.light;
        let bound = Bound {
            buffers: &[
                x.f.into(),
                cmd.data(glims).into(),
                cmd.data(&w.walls).into(),
                cmd.data(&w.solid).into(),
                (&self.depth).into(),
            ],
            images: &[&t.mask, a, b, c],
        };
        let jobs = jobs(glims.len() as u32, w.walls.len() as u32, w.solid.len() as u32);
        self.steps.record(cmd, x.pl, &bound, &jobs);
    }
}

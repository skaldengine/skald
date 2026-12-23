//! Licht in der Ebene: Rundblick jeder Lampe, dann ihr Licht in drei Bilder. Die Kosten hängen an der Zahl der Lampen und
//! nicht daran, wie viele Bilder übereinanderliegen.
use super::Ctx;
use crate::frame::pipes::{F16, overlay};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Blend, Buffer, Cmd, Gpu, Kind, Pipe, Pipelines, vk};

/// Wie `RAYS` in flat_types.slang
const RAYS: u32 = 2048;
/// So viele Lampen brennen höchstens zugleich im Bild
pub const MAX_GLIMS: usize = 256;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LightPush {
    f: u64,
    glims: u64,
    walls: u64,
    solid: u64,
    depth: u64,
    lamps: u32,
    edges: u32,
}
pub struct Light {
    clear: Pipe,
    cast: Pipe,
    solid: Pipe,
    lamp: Pipe,
    depth: Buffer,
}
impl Light {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let file = "flat_light.slang";
        let mut lamp = overlay("flat lamp", file, ["lamp_vs", "lamp_fs"], F16);
        if let Kind::Graphics { colors, blend, .. } = &mut lamp.kind {
            (*colors, *blend) = (vec![F16; 3], Blend::Add);
        }
        Ok(Self {
            clear: pl.compute(file, "clear"),
            cast: pl.compute(file, "cast"),
            solid: pl.add(overlay("flat solid", file, ["solid_vs", "solid_fs"], vk::Format::R8_UNORM)),
            lamp: pl.add(lamp),
            depth: gpu.gpu_buffer("flat shadows", (MAX_GLIMS as u32 * RAYS * 4) as u64)?,
        })
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx) {
        let (w, t) = (x.w, x.t);
        let glims = &w.glims[..w.glims.len().min(MAX_GLIMS)];
        let p = LightPush {
            f: x.f,
            glims: cmd.data(glims),
            walls: cmd.data(&w.walls),
            solid: cmd.data(&w.solid),
            depth: self.depth.addr,
            lamps: glims.len() as u32,
            edges: w.walls.len() as u32,
        };
        if p.lamps > 0 {
            cmd.dispatch(x.pl.get(self.clear), &p, [(p.lamps * RAYS).div_ceil(64), 1, 1]);
            cmd.barrier();
        }
        if p.lamps > 0 && p.edges > 0 {
            cmd.dispatch(x.pl.get(self.cast), &p, [p.edges.div_ceil(32), p.lamps, 1]);
            cmd.barrier();
        }
        let zero = Some([0.0; 4]);
        cmd.render(&[Attach { img: &t.mask, clear: zero }], None, |c| {
            if !w.solid.is_empty() {
                c.bind(x.pl.get(self.solid), &p);
                c.draw(w.solid.len() as u32, 1);
            }
        });
        cmd.sampled(&[&t.mask]);
        let [a, b, c] = &t.light;
        cmd.render(&[a, b, c].map(|img| Attach { img, clear: zero }), None, |c| {
            if p.lamps > 0 {
                c.bind(x.pl.get(self.lamp), &p);
                c.draw(6, p.lamps);
            }
        });
        cmd.sampled(&[a, b, c]);
    }
}

use super::Ctx;
use crate::frame::flat::light::{MAX_GLIMS, RAYS, jobs, pass};
use anyhow::Result;
use skald_wgpu::{Bound, Buffer, Card, Frame, Shaders, Steps};

pub struct Light {
    steps: Steps,
    depth: Buffer,
}
impl Light {
    pub fn new(card: &Card, shaders: &Shaders) -> Result<Self> {
        let depth = card.buffer("flat shadows", MAX_GLIMS as u64 * RAYS as u64 * 4);
        Ok(Self { steps: Steps::new(card, shaders, pass()?)?, depth })
    }
    pub fn record(&self, f: &mut Frame, x: &Ctx) {
        let (w, t) = (x.w, x.t);
        let glims = &w.glims[..w.glims.len().min(MAX_GLIMS)];
        let [a, b, c] = &t.light;
        let (lamps, walls, solid) = (f.data(glims), f.data(&w.walls), f.data(&w.solid));
        let bound = Bound {
            buffers: &[x.f.into(), lamps.into(), walls.into(), solid.into(), (&self.depth).into()],
            images: &[&t.mask, a, b, c],
        };
        self.steps.record(f, &bound, &jobs(glims.len() as u32, w.walls.len() as u32, w.solid.len() as u32));
    }
}

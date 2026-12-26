use crate::frame::{Ctx, Targets, upscale::Upscaler};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_draw::{Format, Go, Pass, Plan, Step};
use skald_gpu::{Bound, Cmd, Pipelines, Steps};

const NO_PICTURE: u32 = 1;
const NO_DEPTH: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct SmoothValues {
    fresh: u32,
}
pub struct Smooth(Steps);
impl Smooth {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        Ok(Self(Steps::new(pl, pass()?)))
    }
}
impl Upscaler for Smooth {
    fn ready(&mut self, _: &Targets) -> Result<bool> {
        Ok(true)
    }
    fn record(&mut self, cmd: &mut Cmd, x: &Ctx, fresh: bool) -> Result<()> {
        let t = x.t;
        let fresh = match (fresh, x.reset) {
            (true, _) => NO_PICTURE | NO_DEPTH,
            (false, 2) => NO_DEPTH,
            _ => 0,
        };
        let bound = Bound {
            buffers: &[x.f.into()],
            images: &[
                &t.hdr[x.cur],
                &t.depth[x.cur],
                &t.motion,
                &t.full.taa[x.old],
                &t.depth[x.old],
                &t.full.taa[x.cur],
            ],
        };
        self.0.record(cmd, x.pl, &bound, &[(Go::Over([t.out[0], t.out[1], 1]), SmoothValues { fresh })]);
        Ok(())
    }
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<SmoothValues>("raster smooth");
    let frame = p.buffer("frame");
    let color = p.image("color", Format::Rgba16F);
    let depth = p.image("depth", Format::Depth32F);
    let motion = p.image("motion", Format::Rgba16F);
    let old = p.image("old", Format::Rgba16F);
    let old_depth = p.image("old depth", Format::Depth32F);
    let made = p.image("made", Format::Rgba16F);
    let step = Step::compute("raster_smooth.slang", "smooth_plain", [8, 8, 1]);
    p.step(step.reads(&[frame, color, depth, motion, old, old_depth]).writes(&[made]));
    p.done()
}

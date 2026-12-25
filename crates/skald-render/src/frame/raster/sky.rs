use super::super::{Ctx, mips::mips};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_draw::{Format, Go, Pass, Plan, Step};
use skald_gpu::{Bound, Cmd, Image, Pipelines, Steps};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct SkyValues {
    size: [u32; 2],
}
pub struct SkyMap(Steps);
impl SkyMap {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        Ok(Self(Steps::new(pl, pass()?)))
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, map: &Image) {
        let size = [map.w(), map.h()];
        let bound = Bound { buffers: &[x.f.into()], images: &[map] };
        self.0.record(cmd, x.pl, &bound, &[(Go::Over([size[0], size[1], 1]), SkyValues { size })]);
        mips(cmd, map);
        cmd.sampled(&[map]);
    }
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<SkyValues>("raster sky");
    let (frame, made) = (p.buffer("frame"), p.image("made", Format::Rgba16F));
    let step = Step::compute("raster_sky.slang", "sky_plain", [8, 8, 1]);
    p.step(step.reads(&[frame]).writes(&[made]));
    p.done()
}

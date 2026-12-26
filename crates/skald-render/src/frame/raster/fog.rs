use crate::{
    Level,
    frame::{Ctx, pipes::F16},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_draw::{Format, Go, Pass, Plan, Step};
use skald_gpu::{Bound, Cmd, Gpu, Image, ImageDesc, Pipelines, Steps};

const SIZES: [[u32; 3]; 5] = [[64, 36, 24], [64, 36, 24], [96, 54, 32], [96, 54, 48], [96, 54, 48]];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct FogValues {
    size: [u32; 3],
}
pub struct Fog {
    steps: Steps,
    pub made: Image,
}
impl Fog {
    pub fn new(gpu: &Gpu, steps: Steps) -> Result<Self> {
        Ok(Self { steps, made: image(gpu, Level::default().of(SIZES))? })
    }
    pub fn steps(pl: &mut Pipelines) -> Result<Steps> {
        Ok(Steps::new(pl, pass()?))
    }
    pub fn fit(&mut self, gpu: &Gpu, level: Level) -> Result<()> {
        let want = level.of(SIZES);
        if want != self.made.size {
            gpu.destroy_image(std::mem::replace(&mut self.made, image(gpu, want)?));
        }
        Ok(())
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx) {
        let size = self.made.size;
        let bound = Bound { buffers: &[x.f.into()], images: &[&self.made] };
        self.steps.record(cmd, x.pl, &bound, &[(Go::Over([size[0], size[1], 1]), FogValues { size })]);
    }
}
fn image(gpu: &Gpu, [w, h, d]: [u32; 3]) -> Result<Image> {
    gpu.image(&ImageDesc::d3("fog in columns", F16, w, h, d).storage())
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<FogValues>("raster fog");
    let (frame, made) = (p.buffer("frame"), p.image("made", Format::Rgba16F));
    p.step(Step::compute("raster_fog.slang", "fog_columns", [8, 8, 1]).reads(&[frame]).writes(&[made]));
    p.done()
}

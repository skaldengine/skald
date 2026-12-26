use crate::frame::Ctx;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_draw::{Format, Go, Pass, Plan, Step};
use skald_gpu::{Bound, Cmd, Gpu, Image, ImageDesc, Pipelines, Steps, vk};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct NearValues {
    size: [u32; 2],
}
pub struct Near {
    steps: Steps,
    img: Option<[Image; 2]>,
}
impl Near {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        Ok(Self { steps: Steps::new(pl, pass()?), img: None })
    }
    pub fn made(&self) -> Option<&Image> {
        self.img.as_ref().map(|i| &i[0])
    }
    pub fn record(&mut self, gpu: &Gpu, cmd: &Cmd, x: &Ctx) -> Result<()> {
        let size = x.t.res.map(|n| n.div_ceil(2));
        let [one, two] = match self.img.take() {
            Some(old) if [old[0].w(), old[0].h()] == size => self.img.insert(old),
            _ => {
                let desc = |name| ImageDesc::d2(name, vk::Format::R8G8B8A8_UNORM, size[0], size[1]).storage();
                self.img.insert([gpu.image(&desc("small shadows a"))?, gpu.image(&desc("small shadows b"))?])
            }
        };
        let bound = Bound { buffers: &[x.f.into()], images: &[&x.t.depth[x.cur], one, two] };
        self.steps.record(cmd, x.pl, &bound, &[(Go::Over([size[0], size[1], 1]), NearValues { size }); 3]);
        Ok(())
    }
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<NearValues>("raster near");
    let frame = p.buffer("frame");
    let depth = p.image("depth", Format::Depth32F);
    let [one, two] = ["one", "two"].map(|n| p.image(n, Format::Rgba8));
    let step = |entry| Step::compute("raster_near.slang", entry, [8, 8, 1]).reads(&[frame, depth]);
    p.step(step("near_look").writes(&[one]));
    p.step(Step::compute("raster_near.slang", "near_across", [8, 8, 1]).reads(&[one]).writes(&[two]));
    p.step(Step::compute("raster_near.slang", "near_down", [8, 8, 1]).reads(&[two]).writes(&[one]));
    p.done()
}

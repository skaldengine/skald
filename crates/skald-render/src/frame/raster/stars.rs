use crate::frame::Ctx;
use anyhow::Result;
use skald_draw::{Blend, Draw, Format, Go, Pass, Plan, Step, Target};
use skald_gpu::{Bound, Buffer, Cmd, Pipe, Pipelines, Steps};

pub struct Stars(Steps);
impl Stars {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        Ok(Self(Steps::later(pl, pass()?)))
    }
    pub fn pipes(&self) -> &[Pipe] {
        self.0.pipes()
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, stars: &Buffer, n: u32) {
        let bound = Bound { buffers: &[x.f.into(), stars.into()], images: &[&x.t.hdr[x.cur], &x.t.depth[x.cur]] };
        self.0.record(cmd, x.pl, &bound, &[(Go::Draw { corners: n * 6, copies: 1 }, ())]);
    }
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<()>("raster stars");
    let (frame, stars) = (p.buffer("frame"), p.buffer("stars"));
    let (color, depth) = (p.image("color", Format::Rgba16F), p.image("depth", Format::Depth32F));
    let draw = Draw::new("stars", "raster_stars.slang", ["stars_vs", "stars_fs"]).blend(Blend::Add);
    p.step(Step::raster(&[Target { image: color, clear: None }], None, &[draw]).reads(&[frame, stars, depth]));
    p.done()
}

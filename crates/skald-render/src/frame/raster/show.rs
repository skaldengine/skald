use super::{Bound, Ctx, Steps};
use anyhow::Result;
use skald_draw::{Format, Go, Pass, Plan, Step};
use skald_gpu::{Buffer, Cmd, Pipelines};

pub struct Show(Steps);
impl Show {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        Ok(Self(Steps::new(pl, pass()?)))
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, visible: &Buffer) {
        let t = x.t;
        let bound = Bound { buffers: &[x.f.into(), visible.into()], images: &[&t.vis, &t.hdr[x.cur], &t.motion] };
        self.0.record(cmd, x.pl, &bound, &[(Go::Over([t.res[0], t.res[1], 1]), ())]);
    }
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<()>("raster show");
    let (frame, visible) = (p.buffer("frame"), p.buffer("visible"));
    let numbers = p.image("numbers", Format::R32U);
    let (color, motion) = (p.image("color", Format::Rgba16F), p.image("motion", Format::Rgba16F));
    let step = Step::compute("raster_show.slang", "show_plain", [8, 8, 1]);
    p.step(step.reads(&[frame, visible, numbers]).writes(&[color, motion]));
    p.done()
}

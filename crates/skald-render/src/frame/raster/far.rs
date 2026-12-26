use super::lists::Lists;
use crate::frame::{
    Ctx,
    portraits::Drawer,
    sieve::{Q_PORTRAIT, QUEUE},
};
use anyhow::Result;
use skald_draw::{Depth, Draw, Format, Go, Pass, Plan, Step, Target};
use skald_gpu::{Bound, Cmd, Pipe, Pipelines, Steps};

const FILE: &str = "raster_far_draw.slang";

pub struct FarTrees {
    pub drawer: Drawer,
    cards: Steps,
}
impl FarTrees {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        Ok(Self { drawer: Drawer::new(pl)?, cards: Steps::later(pl, pass()?) })
    }
    pub fn pipes(&self) -> Vec<Pipe> {
        [self.drawer.pipes(), self.cards.pipes().to_vec()].concat()
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, l: &Lists, portraits: u64) {
        let buffers = &[x.f.into(), (&l.work).into(), (&l.visible).into(), (&l.orders).into(), portraits.into()];
        let bound = Bound { buffers, images: &[&x.t.vis, &x.t.depth[x.cur]] };
        self.cards.record(cmd, x.pl, &bound, &[(Go::Over([1, 1, 1]), ()), (Go::Counted, ())]);
    }
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<()>("raster far");
    let [frame, work, visible, orders, portraits] =
        ["frame", "work", "visible", "orders", "portraits"].map(|n| p.buffer(n));
    let (ids, depth) = (p.image("numbers", Format::R32U), p.image("depth", Format::Depth32F));
    p.step(Step::compute(FILE, "order_far", [1, 1, 1]).reads(&[work]).writes(&[orders]));
    let draw = Draw::new("raster far trees", FILE, ["far_vs", "far_fs"]).counted(orders, Q_PORTRAIT * QUEUE);
    let depth = Depth { image: depth, clear: None, writes: true };
    let step = Step::raster(&[Target { image: ids, clear: None }], Some(depth), &[draw]);
    p.step(step.reads(&[frame, visible, orders, portraits]));
    p.done()
}

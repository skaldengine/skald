use crate::{frame::Ctx, lamps::Store};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_draw::{Go, Pass, Plan, Step};
use skald_gpu::{Bind, Bound, Cmd, Pipelines, Steps};

const LEVELS: u32 = 4;
const CELLS: u32 = 16 * 16 * 16;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(super) struct GridValues {
    level: u32,
}
pub struct LampGrid(Steps);
impl LampGrid {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        Ok(Self(Steps::new(pl, pass()?)))
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, lamps: &mut Store) {
        if lamps.moved() {
            let buffers: &[Bind] = &[x.f.into(), (&lamps.cells).into(), (&lamps.entries).into()];
            cmd.scope("lamps", |cmd| self.0.record(cmd, x.pl, &Bound { buffers, images: &[] }, &jobs()));
        }
    }
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<GridValues>("raster lamps");
    let [frame, cells, entries] = ["frame", "cells", "entries"].map(|n| p.buffer(n));
    for _ in 0..LEVELS {
        let step = Step::compute("raster_lamp_grid.slang", "lamps_near", [64, 1, 1]);
        p.step(step.reads(&[frame]).writes(&[cells, entries]));
    }
    p.done()
}
pub(super) fn jobs() -> Vec<(Go, GridValues)> {
    (0..LEVELS).rev().map(|level| (Go::Over([CELLS, 1, 1]), GridValues { level })).collect()
}

#[test]
fn coarse_cells_come_first_and_all_are_filled() {
    use super::tests::{number, text};
    let types = text("lamp_types.slang").unwrap();
    assert_eq!([number(&types, "GRID_LEVELS"), number(&types, "GRID_CELLS")], [LEVELS, CELLS]);
    assert_eq!(jobs().iter().map(|j| j.1.level).collect::<Vec<_>>(), [3, 2, 1, 0]);
}

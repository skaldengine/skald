//! Ringe auf dem Wasser, von Schritten, Körpern und Tropfen.
use super::{
    super::Ctx,
    WaterPush,
    lake::{CELL, Lake, RINGS, Window},
};
use skald_gpu::{Cmd, Pipe, Pipelines};

pub struct Rings {
    pipe: Pipe,
}
impl Rings {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("water.slang", "ripples") }
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, lake: &Lake, win: &Window, base: &WaterPush) {
        let (v, new, old) = (x.v, &lake.rings[x.cur], &lake.rings[x.old]);
        let drops = if v.drops.is_empty() { vec![[0.0; 4]] } else { v.drops.clone() };
        cmd.sampled(&[old]).storage(&[new]);
        let push = WaterPush {
            w: cmd.data(&drops),
            count: v.drops.len() as u32,
            src: old.tex,
            dst: new.rw[0],
            patch: CELL,
            corner: win.corner.into(),
            shift: win.shift,
            id: lake.river.flow[0].tex,
            dir: lake.river.ground[lake.river.at].tex,
            ..*base
        };
        cmd.dispatch_px(x.pl.get(self.pipe), &push, RINGS, RINGS);
        cmd.sampled(&[new]);
    }
}

mod lamps;
mod lists;
mod plan;
mod shade;
mod sky;
mod smooth;
#[cfg(test)]
pub(super) mod tests;

pub use shade::Kinds;
pub use smooth::Smooth;

use super::{
    Ctx,
    geometry::Task,
    pyramid::Pyramid,
    shade::{self as shadow, Shadows},
};
use crate::lamps::Store;
use anyhow::Result;
use lamps::LampGrid;
use lists::Lists;
use plan::Values;
use shade::Shade;
use skald_gpu::{Bound, Buffer, Cmd, Gpu, Image, Pipe, Pipelines, Steps};
use sky::SkyMap;

pub struct Raster {
    first: Steps,
    second: Steps,
    pyramid: Pyramid,
    sky: SkyMap,
    shade: Shade,
    lamps: LampGrid,
    pub(super) shadows: Shadows,
    pub kinds: Kinds,
    pub(crate) lists: Lists,
}
pub struct Made(Steps, Steps, Pyramid, SkyMap, Shade, LampGrid, shadow::Made);
impl Raster {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let Made(first, second, pyramid, sky, shade, lamps, shadows) = Self::steps(pl)?;
        let (shadows, lists) = (Shadows::new(gpu, shadows)?, Lists::new(gpu)?);
        Ok(Self { first, second, pyramid, sky, shade, lamps, shadows, kinds: Kinds::default(), lists })
    }
    pub fn steps(pl: &mut Pipelines) -> Result<Made> {
        let (first, second) = (Steps::new(pl, plan::first()?), Steps::new(pl, plan::second()?));
        let (pyramid, sky, shade) = (Pyramid::new(pl), SkyMap::new(pl)?, Shade::new(pl)?);
        Ok(Made(first, second, pyramid, sky, shade, LampGrid::new(pl)?, Shadows::steps(pl)?))
    }
    pub fn wanted(&self, k: Kinds) -> impl Iterator<Item = Pipe> + use<> {
        self.shade.wanted(k)
    }
    pub(crate) fn visible(&self) -> &Buffer {
        &self.lists.visible
    }
    pub(super) fn shadows(&mut self, cmd: &mut Cmd, x: &Ctx, task: &Task, n: u64) -> Result<bool> {
        self.lists.begin(cmd);
        self.shadows.record(cmd, x, &self.lists.work, task.depth, n)
    }
    pub(super) fn geometry(&mut self, cmd: &mut Cmd, x: &Ctx, task: &Task, (n, asked): (u64, bool)) {
        let (t, hz) = (x.t, &x.t.hzb);
        let [first_row, most_rows] = task.rows;
        let v =
            Values { phase: 0, level: 0, pyramid_size: [hz.w(), hz.h()], pyramid_mips: hz.mips, first_row, most_rows };
        let (l, low) = (&self.lists, &task.low);
        let bound = Bound {
            buffers: &[
                x.f.into(),
                (&l.work).into(),
                (&l.visible).into(),
                (&l.orders).into(),
                low.fields.into(),
                low.blocks.into(),
                low.rows.into(),
            ],
            images: &[&t.vis, &t.depth[x.cur], hz],
        };
        cmd.scope("geometry", |cmd| {
            self.first.record(cmd, x.pl, &bound, &plan::first_jobs(task.things, low.count, task.depth, asked, v));
        });
        cmd.scope("recheck", |cmd| {
            cmd.barrier();
            self.pyramid.record(cmd, x);
            self.second.record(cmd, x.pl, &bound, &plan::second_jobs(task.depth, v));
            self.pyramid.record(cmd, x);
            l.copy_back(cmd, n);
        });
    }
    pub(super) fn sky(&self, cmd: &mut Cmd, x: &Ctx, map: &Image) {
        cmd.scope("tracks+sky", |cmd| self.sky.record(cmd, x, map));
    }
    pub(super) fn lamps(&self, cmd: &mut Cmd, x: &Ctx, lamps: &mut Store) {
        self.lamps.record(cmd, x, lamps);
    }
    pub(super) fn shade(&self, cmd: &mut Cmd, x: &Ctx) -> Result<()> {
        cmd.scope("materials", |cmd| self.shade.record(cmd, x, &self.lists.visible, self.kinds))
    }
}

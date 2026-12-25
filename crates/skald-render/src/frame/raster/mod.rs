mod lists;
mod plan;
mod show;
#[cfg(test)]
mod tests;

use super::{Ctx, geometry::Task, pyramid::Pyramid};
use anyhow::Result;
use lists::Lists;
use plan::Values;
use show::Show;
use skald_gpu::{Bound, Buffer, Cmd, Gpu, Pipelines, Steps};

pub struct Raster {
    first: Steps,
    second: Steps,
    pyramid: Pyramid,
    show: Show,
    pub(crate) lists: Lists,
}
impl Raster {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let (first, second, pyramid, show) = Self::steps(pl)?;
        Ok(Self { first, second, pyramid, show, lists: Lists::new(gpu)? })
    }
    pub fn steps(pl: &mut Pipelines) -> Result<(Steps, Steps, Pyramid, Show)> {
        Ok((Steps::new(pl, plan::first()?), Steps::new(pl, plan::second()?), Pyramid::new(pl), Show::new(pl)?))
    }
    pub(crate) fn visible(&self) -> &Buffer {
        &self.lists.visible
    }
    pub(super) fn geometry(&mut self, cmd: &mut Cmd, x: &Ctx, task: &Task, n: u64) {
        let (t, hz) = (x.t, &x.t.hzb);
        let v = Values { phase: 0, level: 0, pyramid_size: [hz.w(), hz.h()], pyramid_mips: hz.mips };
        self.lists.begin(cmd);
        let l = &self.lists;
        let bound = Bound {
            buffers: &[x.f.into(), (&l.work).into(), (&l.visible).into(), (&l.orders).into()],
            images: &[&t.vis, &t.depth[x.cur], hz],
        };
        cmd.scope("geometry", |cmd| {
            self.first.record(cmd, x.pl, &bound, &plan::first_jobs(task.things, task.depth, v));
        });
        cmd.scope("recheck", |cmd| {
            cmd.barrier();
            self.pyramid.record(cmd, x);
            self.second.record(cmd, x.pl, &bound, &plan::second_jobs(task.depth, v));
            self.pyramid.record(cmd, x);
            l.copy_back(cmd, n);
        });
    }
    pub(super) fn show(&self, cmd: &mut Cmd, x: &Ctx) {
        cmd.scope("materials", |cmd| self.show.record(cmd, x, &self.lists.visible));
    }
}

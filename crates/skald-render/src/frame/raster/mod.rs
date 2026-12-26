mod clouds;
mod fog;
mod lists;
mod near;
mod plan;
mod shade;
mod sky;
mod smooth;
mod stars;
#[cfg(test)]
mod tests;
mod turn;

pub use shade::Kinds;
pub use smooth::Smooth;

use super::{Ctx, geometry::Task, pyramid::Pyramid};
use crate::{AIR_CLOUDS, AIR_SKY, Quality, Rays};
use anyhow::{Context, Result};
use clouds::Clouds;
use fog::Fog;
use lists::Lists;
use near::Near;
use plan::Values;
use shade::Shade;
use skald_gpu::{Bound, Buffer, Cmd, Gpu, Image, Pipe, Pipelines, Steps};
use sky::SkyMap;
use stars::Stars;

pub struct Raster {
    first: Steps,
    second: Steps,
    pyramid: Pyramid,
    sky: SkyMap,
    shade: Shade,
    stars: Stars,
    near: Near,
    pub(super) clouds: Clouds,
    pub(super) fog: Fog,
    pub kinds: Kinds,
    pub(crate) lists: Lists,
}
pub struct Made(Steps, Steps, Pyramid, SkyMap, Shade, Near, Stars, Clouds, Steps);
impl Raster {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let Made(first, second, pyramid, sky, shade, near, stars, clouds, fog) = Self::steps(pl)?;
        let (fog, lists) = (Fog::new(gpu, fog)?, Lists::new(gpu)?);
        Ok(Self { first, second, pyramid, sky, shade, near, stars, clouds, fog, kinds: Kinds::default(), lists })
    }
    pub fn steps(pl: &mut Pipelines) -> Result<Made> {
        let (first, second) = (Steps::new(pl, plan::first()?), Steps::new(pl, plan::second()?));
        let (pyramid, sky, shade) = (Pyramid::new(pl), SkyMap::new(pl)?, Shade::new(pl)?);
        let (near, stars, clouds) = (Near::new(pl)?, Stars::new(pl)?, Clouds::new(pl)?);
        Ok(Made(first, second, pyramid, sky, shade, near, stars, clouds, Fog::steps(pl)?))
    }
    pub fn wanted(&self, k: Kinds, air: u32) -> impl Iterator<Item = Pipe> + use<> {
        let some = |on: u32, pipes: &[Pipe]| if air & on != 0 { pipes.to_vec() } else { vec![] };
        self.shade.wanted(k).chain(some(AIR_CLOUDS, self.clouds.pipes())).chain(some(AIR_SKY, self.stars.pipes()))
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
    pub(super) fn sky(&self, cmd: &Cmd, x: &Ctx, map: &Image) {
        self.sky.record(cmd, x, map);
    }
    pub(super) fn stars(&self, cmd: &mut Cmd, x: &Ctx, stars: &Buffer, n: u32) {
        cmd.scope("stars", |cmd| self.stars.record(cmd, x, stars, n));
    }
    pub(super) fn near(&mut self, gpu: &Gpu, cmd: &mut Cmd, x: &Ctx) -> Result<()> {
        cmd.scope("small shadows", |cmd| self.near.record(gpu, cmd, x))
    }
    pub(super) fn shade(&self, cmd: &mut Cmd, x: &Ctx, q: &Quality) -> Result<()> {
        let close = self.near.made().context("the small shadows are drawn before the light")?;
        let (images, mirror) = ((&self.lists.visible, close), q.reflections >= Rays::Half);
        cmd.scope("materials", |cmd| self.shade.record(cmd, x, images, self.kinds, mirror))
    }
}

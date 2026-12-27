mod clouds;
mod far;
mod fog;
mod lamps;
mod lists;
mod near;
mod plan;
mod rain;
mod shade;
mod shine;
mod sky;
mod smooth;
mod stars;
#[cfg(test)]
pub(super) mod tests;
mod turn;
mod veils;
mod water;

pub use rain::{air_of, blow};
pub use shade::Kinds;
pub use smooth::Smooth;

use super::{
    Ctx, Effects,
    geometry::Task,
    pyramid::Pyramid,
    shade::{self as shadow, Shadows},
    volumes::Volumes,
};
use crate::{AIR_CLOUDS, AIR_SKY, AIR_WEATHER, Level, Quality, Rare, Rays, lamps::Store};
use anyhow::{Context, Result};
use clouds::Clouds;
use far::FarTrees;
use fog::Fog;
use lamps::LampGrid;
use lists::Lists;
use near::Near;
use plan::Values;
use rain::Rain;
use shade::Shade;
use skald_gpu::{Bound, Buffer, Cmd, Gpu, Image, Pipe, Pipelines, Steps};
use sky::SkyMap;
use stars::Stars;
use veils::Veils;
use water::Water;

pub struct Raster {
    first: Steps,
    second: Steps,
    pyramid: Pyramid,
    sky: SkyMap,
    shade: Shade,
    stars: Stars,
    pub(crate) veils: Veils,
    rain: Rain,
    near: Near,
    pub(super) far: FarTrees,
    pub(crate) water: Water,
    pub(super) clouds: Clouds,
    pub(super) fog: Fog,
    lamps: LampGrid,
    pub(super) shadows: Shadows,
    pub kinds: Kinds,
    pub(crate) lists: Lists,
}
pub struct Made {
    first: Steps,
    second: Steps,
    pyramid: Pyramid,
    sky: SkyMap,
    shade: Shade,
    stars: Stars,
    veils: Veils,
    rain: Rain,
    near: Near,
    far: FarTrees,
    water: Water,
    clouds: Clouds,
    fog: Steps,
    lamps: LampGrid,
    shadows: shadow::Made,
}
impl Raster {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let m = Self::steps(pl)?;
        Ok(Self {
            first: m.first,
            second: m.second,
            pyramid: m.pyramid,
            sky: m.sky,
            shade: m.shade,
            stars: m.stars,
            veils: m.veils,
            rain: m.rain,
            near: m.near,
            far: m.far,
            water: m.water,
            clouds: m.clouds,
            fog: Fog::new(gpu, m.fog)?,
            lamps: m.lamps,
            shadows: Shadows::new(gpu, m.shadows)?,
            kinds: Kinds::default(),
            lists: Lists::new(gpu)?,
        })
    }
    pub fn steps(pl: &mut Pipelines) -> Result<Made> {
        Ok(Made {
            first: Steps::new(pl, plan::first()?),
            second: Steps::new(pl, plan::second()?),
            pyramid: Pyramid::new(pl),
            sky: SkyMap::new(pl)?,
            shade: Shade::new(pl)?,
            stars: Stars::new(pl)?,
            veils: Veils::new(pl)?,
            rain: Rain::new(pl)?,
            near: Near::new(pl)?,
            far: FarTrees::new(pl)?,
            water: Water::new(pl)?,
            clouds: Clouds::new(pl)?,
            fog: Fog::steps(pl)?,
            lamps: LampGrid::new(pl)?,
            shadows: Shadows::steps(pl)?,
        })
    }
    pub fn wanted(&self, k: Kinds, air: u32) -> impl Iterator<Item = Pipe> + use<> {
        let some = |on: u32, pipes: &[Pipe]| if air & on != 0 { pipes.to_vec() } else { vec![] };
        let sky = some(AIR_CLOUDS, self.clouds.pipes()).into_iter().chain(some(AIR_SKY, self.stars.pipes()));
        self.shade.wanted(k).chain(sky).chain(some(AIR_WEATHER, self.rain.pipes())).chain(self.water.pipes())
    }
    pub fn expected(&self, land: bool, r: Rare) -> impl Iterator<Item = Pipe> + use<> {
        let of = |marked| Kinds { rich: r.rich, marked, land, far: false };
        let air = AIR_CLOUDS | AIR_SKY | AIR_WEATHER;
        let marked = Some(of(true)).filter(|_| r.decals).into_iter().flat_map(|k| self.shade.wanted(k));
        let far = Some(()).filter(|_| r.far).into_iter().flat_map(|_| self.wanted_far());
        self.wanted(of(false), air).chain(marked).chain(far).collect::<Vec<_>>().into_iter()
    }
    pub fn wanted_far(&self) -> impl Iterator<Item = Pipe> + use<> {
        let shade = self.shade.wanted(Kinds { far: true, ..Default::default() });
        self.far.pipes().into_iter().chain(self.shadows.wood.pipes()).chain(shade)
    }
    pub(crate) fn visible(&self) -> &Buffer {
        &self.lists.visible
    }
    pub(super) fn shadows(&mut self, cmd: &mut Cmd, x: &Ctx, task: &Task, n: u64) -> Result<bool> {
        self.lists.begin(cmd);
        self.shadows.record(cmd, x, &self.lists.work, task.depth, n)
    }
    pub(super) fn woods(&mut self, cmd: &mut Cmd, x: &Ctx, sheets: u64) -> Result<()> {
        if sheets == 0 { Ok(()) } else { self.shadows.woods(cmd, x, sheets) }
    }
    pub(super) fn geometry(&mut self, cmd: &mut Cmd, x: &Ctx, task: &Task, (n, asked): (u64, bool)) {
        let (t, hz) = (x.t, &x.t.hzb);
        let [first_row, most_rows] = task.rows;
        let v = Values {
            phase: 0,
            level: 0,
            pyramid_size: [hz.w(), hz.h()],
            pyramid_mips: hz.mips,
            first_row,
            most_rows,
            far_px: task.far.px,
        };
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
            if task.far.at != 0 {
                self.far.record(cmd, x, l, task.far.at);
            }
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
    pub(super) fn lamps(&self, cmd: &mut Cmd, x: &Ctx, lamps: &mut Store) {
        self.lamps.record(cmd, x, lamps);
    }
    pub(super) fn stars(&self, cmd: &mut Cmd, x: &Ctx, stars: &Buffer, n: u32) {
        cmd.scope("stars", |cmd| self.stars.record(cmd, x, stars, n));
    }
    pub(super) fn fall(&self, cmd: &mut Cmd, x: &Ctx, fine: f32) {
        if air_of(x.v) & AIR_WEATHER != 0 {
            cmd.scope("particles", |cmd| self.rain.record(cmd, x, fine.min(1.5)));
        }
    }
    pub(super) fn water(&mut self, gpu: &Gpu, cmd: &mut Cmd, x: &Ctx, q: &Quality) -> Result<()> {
        let mirror = q.reflections >= Rays::Half && x.reset != 1;
        cmd.scope("water", |cmd| self.water.record(gpu, cmd, x, (mirror, q.water)))
    }
    pub(super) fn veils(&self, cmd: &mut Cmd, x: &Ctx, smoke: (&Volumes, &Effects), shine: (&Store, Level)) {
        self.veils.record(cmd, x, smoke, (shine.0.table(), shine.1));
    }
    pub(super) fn near(&mut self, gpu: &Gpu, cmd: &mut Cmd, x: &Ctx) -> Result<()> {
        cmd.scope("small shadows", |cmd| self.near.record(gpu, cmd, x))
    }
    pub(super) fn shade(&self, cmd: &mut Cmd, x: &Ctx, q: &Quality, portraits: u64) -> Result<()> {
        let close = self.near.made().context("the small shadows are drawn before the light")?;
        let (images, mirror) = ((&self.lists.visible, portraits, close), q.reflections >= Rays::Half);
        cmd.scope("materials", |cmd| self.shade.record(cmd, x, images, self.kinds, mirror))
    }
}

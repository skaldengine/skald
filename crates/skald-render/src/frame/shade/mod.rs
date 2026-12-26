mod cascades;
mod casters;
mod lists;
mod memory;
mod plan;
mod roof;
#[cfg(test)]
mod tests;

pub use casters::Stage;

use super::Ctx;
use crate::Env;
use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use cascades::{Cascade, Fit, Grade, MOST, NOWHERE};
use casters::{Caster, casters};
use glam::Vec3;
use lists::{Lists, NODES, SIGHTS};
use memory::{Memory, Seen};
use roof::Roofs;
use skald_gpu::{Bind, Bound, Buffer, Cmd, Gpu, Image, ImageDesc, Pipelines, Steps, vk};
use skald_work::part;

const START: u64 = 1 << 10;
const TURNED: f32 = 0.0026;
const TURNED_FAR: f32 = 0.05;
const LATE: u64 = 15;
const REST: u64 = 8;
const PAGES_REST: u64 = 20;
const OLD: u64 = 600;
const FINE: f32 = 0.75;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SightGpu {
    vp: [f32; 16],
    sides: [[f32; 4]; 5],
    to_light: [f32; 4],
    texel: f32,
    spread: f32,
    corner: [u32; 2],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct CascadeGpu {
    across: [f32; 4],
    down: [f32; 4],
    near: [f32; 4],
    busy: [f32; 4],
    texel: f32,
    reach: f32,
    range: f32,
    still: u32,
    moving: u32,
    pad: [u32; 3],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct ShadesGpu {
    maps: u64,
    count: u32,
    size: u32,
    soft: u32,
    pad: u32,
}

#[derive(Default)]
struct Work {
    sights: Vec<SightGpu>,
    slots: Vec<usize>,
    seeds: Vec<u32>,
}

pub struct Made(Steps);
pub struct Shadows {
    steps: Steps,
    grade: Grade,
    lists: Lists,
    maps: [Option<Image>; SIGHTS],
    all: [Option<Cascade>; MOST],
    rough: [f32; SIGHTS],
    memory: Memory,
    turn: u64,
    eye: Vec3,
    work: Work,
    pub(super) roofs: Roofs,
}
impl Shadows {
    pub fn new(gpu: &Gpu, Made(steps): Made) -> Result<Self> {
        Ok(Self {
            steps,
            grade: Grade::of(gpu),
            lists: Lists::new(gpu)?,
            maps: Default::default(),
            all: [None; MOST],
            rough: [1.0; SIGHTS],
            memory: Memory::default(),
            turn: START,
            eye: Vec3::ZERO,
            work: Work::default(),
            roofs: Roofs::default(),
        })
    }
    pub fn steps(pl: &mut Pipelines) -> Result<Made> {
        Ok(Made(Steps::new(pl, plan::pass()?)))
    }
    pub fn forget(&mut self) {
        self.all = [None; MOST];
        self.memory.forget();
    }
    pub fn figures(&self) -> f32 {
        self.grade.reach[1]
    }

    pub fn aim(&mut self, gpu: &Gpu, cmd: &Cmd, e: &Env, s: &Stage, (live, now): (bool, u64)) -> Result<u64> {
        part!("shadows");
        self.turn += 1;
        self.work = Work::default();
        self.keep_to_the_budget(now, live);
        let bright = Vec3::from(e.sun_color).max_element() * e.sun_strength;
        if bright <= 0.0 {
            self.forget();
            return Ok(0);
        }
        if !live || s.fresh || self.all[0].is_none() {
            self.forget();
        }
        let mut anew = self.follow(e.sun_dir(), s.eye);
        let who = casters(s, &self.all);
        let seen = self.memory.look(self.turn, &who);
        if !anew.contains(&true)
            && let Some(nr) = self.stale(&seen, s.arrived)
        {
            anew[nr] = true;
        }
        for (nr, _) in anew.into_iter().enumerate().filter(|a| a.1) {
            self.memory.draw(nr, &who);
            self.draw_still(nr, &who, s.arrived);
        }
        for (nr, anew) in anew.into_iter().enumerate() {
            if anew || nr < 2 || (self.turn + nr as u64).is_multiple_of(2) {
                self.draw_moving(nr, &who);
            }
        }
        for slot in self.work.slots.clone() {
            if self.maps[slot].is_none() {
                let d = ImageDesc::d2("shadow map", vk::Format::D32_SFLOAT, self.grade.size, self.grade.size).depth();
                self.maps[slot] = Some(gpu.image(&d)?);
            }
        }
        Ok(self.table(cmd))
    }

    fn keep_to_the_budget(&mut self, now: u64, live: bool) {
        for (slot, n) in self.lists.triangles(now) {
            let most = self.grade.triangles / if slot % 2 == 0 { 2 } else { 6 };
            let r = &mut self.rough[slot];
            *r = if !live {
                1.0
            } else if n > most {
                (*r * 1.25).min(16.0)
            } else if n < most / 2 {
                (*r / 1.1).max(1.0)
            } else {
                *r
            };
        }
    }
    fn follow(&mut self, sun: Vec3, eye: Vec3) -> [bool; MOST] {
        let way = eye - std::mem::replace(&mut self.eye, eye);
        let way = if way.length() > 1e-3 { way } else { Vec3::ZERO };
        let off = |c: &Option<Cascade>| c.as_ref().map_or(1.0, |c| c.fit.turned(sun));
        let lost = |c: &Option<Cascade>| c.as_ref().is_none_or(|c| !c.fit.holds(eye)) || off(c) > TURNED_FAR;
        let used = self.grade.reach.len();
        let mut anew: [bool; MOST] = std::array::from_fn(|nr| nr < used && lost(&self.all[nr]));
        if !anew.contains(&true) {
            let most = (0..used).max_by(|a, b| off(&self.all[*a]).total_cmp(&off(&self.all[*b])));
            most.into_iter().filter(|nr| off(&self.all[*nr]) > TURNED).for_each(|nr| anew[nr] = true);
        }
        for nr in (0..used).filter(|nr| anew[*nr]) {
            let fit = Fit::new(sun, eye, way, self.grade.reach[nr], self.grade.size);
            self.all[nr] = Some(Cascade { fit, drawn: self.turn, arrived: 0, busy: NOWHERE });
        }
        anew
    }
    fn stale(&self, seen: &Seen, arrived: u64) -> Option<usize> {
        let why = |nr: usize| {
            let c = self.all[nr].as_ref()?;
            let age = self.turn - c.drawn;
            let late = seen.waits[nr] >= LATE && age >= REST;
            let finer = arrived != c.arrived && age >= PAGES_REST;
            (seen.gone[nr] || late || finer || age > OLD).then_some((seen.gone[nr], age, nr))
        };
        (0..self.grade.reach.len()).filter_map(why).max().map(|w| w.2)
    }

    fn draw_still(&mut self, nr: usize, who: &[Caster], arrived: u64) {
        let memory = &self.memory;
        let seeds: Vec<u32> = who.iter().filter(|c| memory.drawn(c) >> nr & 1 != 0).map(|c| c.thing).collect();
        self.add(nr, nr * 2, seeds);
        if let Some(c) = &mut self.all[nr] {
            (c.drawn, c.arrived) = (self.turn, arrived);
        }
    }
    fn draw_moving(&mut self, nr: usize, who: &[Caster]) {
        let Some(c) = &mut self.all[nr] else { return };
        c.busy = NOWHERE;
        let memory = &self.memory;
        let mut seeds = vec![];
        for w in who.iter().filter(|w| w.near >> nr & 1 != 0 && memory.drawn(w) >> nr & 1 == 0) {
            let [x0, y0, x1, y1] = c.fit.place_of(w.mid, w.r);
            let b = &mut c.busy;
            *b = [b[0].min(x0), b[1].min(y0), b[2].max(x1), b[3].max(y1)];
            seeds.push(w.thing);
        }
        if !seeds.is_empty() {
            self.add(nr, nr * 2 + 1, seeds);
        }
    }
    fn add(&mut self, nr: usize, slot: usize, seeds: Vec<u32>) {
        let Some(c) = &self.all[nr] else { return };
        let f = &c.fit;
        let bits = (self.work.sights.len() as u32) << 21;
        self.work.seeds.extend(seeds.into_iter().map(|s| s | bits));
        self.work.slots.push(slot);
        self.work.sights.push(SightGpu {
            vp: f.matrix().to_cols_array(),
            sides: f.sides().map(|s| s.to_array()),
            to_light: f.sun.extend(0.0).to_array(),
            texel: f.texel * FINE * self.rough[slot],
            spread: 0.0,
            corner: f.corner(self.grade.size),
        });
    }
    fn table(&self, cmd: &Cmd) -> u64 {
        let tex = |slot: usize| self.maps[slot].as_ref().map_or(u32::MAX, |m| m.tex);
        let row = |(nr, c): (usize, &Cascade)| {
            let [across, down, near] = c.fit.on_map().map(|r| r.to_array());
            CascadeGpu {
                across,
                down,
                near,
                busy: c.busy,
                texel: c.fit.texel,
                reach: c.fit.reach,
                range: c.fit.range(),
                still: tex(nr * 2),
                moving: tex(nr * 2 + 1),
                pad: [0; 3],
            }
        };
        let rows: Vec<_> = self.all.iter().enumerate().filter_map(|(nr, c)| Some(row((nr, c.as_ref()?)))).collect();
        let (size, soft) = (self.grade.size, self.grade.soft as u32);
        cmd.data(&[ShadesGpu { maps: cmd.data(&rows), count: rows.len() as u32, size, soft, pad: 0 }])
    }

    pub(super) fn record(&mut self, cmd: &mut Cmd, x: &Ctx, asks: &Buffer, depth: u32, now: u64) -> Result<bool> {
        let covered = self.roofs.record(cmd, x, &self.steps, (asks, depth))?;
        let w = std::mem::take(&mut self.work);
        let Some(first) = w.slots.first() else { return Ok(covered) };
        let map = |k: usize| self.maps[w.slots.get(k).copied().unwrap_or(*first)].as_ref();
        let maps: Vec<&Image> = (0..SIGHTS).map(map).collect::<Option<_>>().context("a shadow map is missing")?;
        let count = w.seeds.len().min(NODES as usize) as u32;
        let seeds = if w.seeds.is_empty() { cmd.data(&[0u32]) } else { cmd.data(&w.seeds) };
        let l = &self.lists;
        let buffers: &[Bind] = &[
            x.f.into(),
            cmd.data(&w.sights).into(),
            seeds.into(),
            (&l.work).into(),
            (&l.visible).into(),
            (&l.orders).into(),
            asks.into(),
        ];
        cmd.scope("shadows", |cmd| {
            let jobs = plan::jobs(count, depth, w.sights.len(), covered);
            self.steps.record(cmd, x.pl, &Bound { buffers, images: &maps }, &jobs);
        });
        self.lists.copy_back(cmd, now, w.slots);
        Ok(true)
    }
}

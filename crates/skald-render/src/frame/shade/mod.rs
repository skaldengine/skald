mod budget;
mod cascades;
mod casters;
pub(super) mod gpu;
mod lamps;
pub(super) mod lists;
mod look;
mod memory;
pub(super) mod plan;
mod roof;
#[cfg(test)]
mod tests;
pub(super) mod wood;

pub use casters::Stage;

use super::Ctx;
use crate::Env;
use anyhow::{Context, Result};
use bytemuck::Zeroable;
use cascades::{Cascade, Fit, Grade, MOST, NOWHERE, heart};
use casters::{Caster, casters};
use glam::Vec3;
use gpu::{CascadeGpu, ShadesGpu, SightGpu, Work};
use lamps::{LampFaceGpu, LampMapGpu, LampShadows};
use lists::{Lists, NODES, SIGHTS};
use look::IMAGES;
use memory::{Memory, Seen};
use roof::Roofs;
use skald_gpu::{Bind, Bound, Buffer, Cmd, Gpu, Image, ImageDesc, Pipelines, Steps, vk};
use skald_work::part;
use wood::Wood;

const START: u64 = 1 << 10;
const TURNED: f32 = 0.0026;
const TURNED_FAR: f32 = 0.05;
const LATE: u64 = 15;
const REST: u64 = 8;
const PAGES_REST: u64 = 20;
const OLD: u64 = 600;
const FINE: f32 = 0.75;
const BLURRED: f32 = 0.5;
const SUN: usize = MOST * 2;

pub struct Made(Steps, Steps);
pub struct Shadows {
    steps: Steps,
    grade: Grade,
    lists: Lists,
    maps: Vec<Option<Image>>,
    all: [Option<Cascade>; MOST],
    rough: [f32; SUN],
    loads: Vec<f32>,
    short: [bool; MOST],
    lamps: LampShadows,
    memory: Memory,
    turn: u64,
    hearts: [Vec3; MOST],
    eye: Vec3,
    sun_radius: f32,
    work: Work,
    pub(super) roofs: Roofs,
    pub(super) wood: Wood,
}
impl Shadows {
    pub fn new(gpu: &Gpu, Made(steps, wood): Made) -> Result<Self> {
        let grade = Grade::of(gpu);
        Ok(Self {
            steps,
            grade,
            lists: Lists::new(gpu)?,
            maps: std::iter::repeat_with(|| None).take(SUN + grade.lamps.most * IMAGES).collect(),
            all: [None; MOST],
            rough: [1.0; SUN],
            loads: vec![0.0; SUN + grade.lamps.most * IMAGES],
            short: [false; MOST],
            lamps: LampShadows::default(),
            memory: Memory::default(),
            turn: START,
            hearts: [Vec3::ZERO; MOST],
            eye: Vec3::ZERO,
            sun_radius: 0.0,
            work: Work::default(),
            roofs: Roofs::default(),
            wood: Wood::new(wood),
        })
    }
    pub fn steps(pl: &mut Pipelines) -> Result<Made> {
        Ok(Made(Steps::new(pl, plan::pass()?), Steps::later(pl, wood::pass()?)))
    }
    pub fn forget(&mut self) {
        self.forget_sun();
        self.lamps.forget();
    }
    fn forget_sun(&mut self) {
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
        if s.fresh {
            self.forget();
        }
        let bright = Vec3::from(e.sun_color).max_element() * e.sun_strength;
        if !live || bright <= 0.0 || self.all[0].is_none() {
            self.forget_sun();
        }
        self.sun_radius = e.sun_radius();
        self.hearts = [s.eye; MOST];
        self.hearts[0] = heart(s.eye, s.look, self.grade.reach[0]);
        let anew = if bright > 0.0 { self.follow(e.sun_dir(), s.eye) } else { [false; MOST] };
        self.lamps.choose(s.lamps, s.eye, (self.grade.lamps.most, self.grade.lamps.size));
        let who = casters(s, &self.all, &self.lamps);
        if bright > 0.0 {
            self.draw_sun(anew, &who, s.arrived);
        }
        self.draw_lamps(&who, s.arrived);
        for (slot, _) in self.work.slots.clone() {
            if self.maps[slot].is_none() {
                let size = self.size_of(slot);
                let d = ImageDesc::d2("shadow map", vk::Format::D32_SFLOAT, size, size).depth();
                self.maps[slot] = Some(gpu.image(&d)?);
            }
        }
        Ok(self.table(cmd, s.lamps.len()))
    }
    fn size_of(&self, slot: usize) -> u32 {
        let face = slot.checked_sub(SUN).map(|k| k % IMAGES);
        face.map_or(self.grade.size, |f| self.grade.lamps.size << (f == IMAGES - 1) as u32)
    }
    fn draw_sun(&mut self, mut anew: [bool; MOST], who: &[Caster], arrived: u64) {
        let seen = self.memory.look(self.turn, who);
        if !anew.contains(&true)
            && let Some(nr) = self.stale(&seen, arrived)
        {
            anew[nr] = true;
        }
        for (nr, _) in anew.into_iter().enumerate().filter(|a| a.1) {
            self.memory.draw(nr, who);
            self.draw_still(nr, who, arrived);
        }
        for (nr, anew) in anew.into_iter().enumerate() {
            if anew || nr < 2 || (self.turn + nr as u64).is_multiple_of(2) {
                self.draw_moving(nr, who);
            }
        }
    }
    fn draw_lamps(&mut self, who: &[Caster], arrived: u64) {
        let l = &self.grade.lamps;
        let room = (SIGHTS - self.work.sights.len()).min(l.faces);
        for (k, face) in self.lamps.due(who, (self.turn, arrived), (room, l.again)) {
            let Some(h) = &self.lamps.all[k] else { continue };
            let on = |c: &&Caster| c.lamps >> k & 1 != 0 && h.look.falls_on(c.mid, c.r) >> face & 1 != 0;
            let things: Vec<u32> = who.iter().filter(on).map(|c| c.thing).collect();
            self.work.add((SUN + k * IMAGES + face, h.rough), h.look.sight(face, h.rough), &things);
        }
    }

    fn follow(&mut self, sun: Vec3, eye: Vec3) -> [bool; MOST] {
        let way = eye - std::mem::replace(&mut self.eye, eye);
        let way = if way.length() > 1e-3 { way } else { Vec3::ZERO };
        let off = |c: &Option<Cascade>| c.as_ref().map_or(1.0, |c| c.fit.turned(sun));
        let hearts = self.hearts;
        let lost = |nr: usize| {
            let c = &self.all[nr];
            c.as_ref().is_none_or(|c| !c.fit.holds(hearts[nr])) || off(c) > TURNED_FAR
        };
        let used = self.grade.reach.len();
        let mut anew: [bool; MOST] = std::array::from_fn(|nr| nr < used && lost(nr));
        if !anew.contains(&true) {
            let most = (0..used).max_by(|a, b| off(&self.all[*a]).total_cmp(&off(&self.all[*b])));
            most.into_iter().filter(|nr| off(&self.all[*nr]) > TURNED).for_each(|nr| anew[nr] = true);
        }
        for nr in (0..used).filter(|nr| anew[*nr]) {
            let fit = Fit::new(sun, hearts[nr], way, self.grade.reach[nr], self.grade.size);
            self.all[nr] = Some(Cascade { fit, drawn: self.turn, arrived: 0, busy: NOWHERE, wood: 0 });
        }
        anew
    }
    fn stale(&self, seen: &Seen, arrived: u64) -> Option<usize> {
        let why = |nr: usize| {
            let c = self.all[nr].as_ref()?;
            let age = self.turn - c.drawn;
            let late = age >= REST && (seen.waits[nr] >= LATE || self.wood.differs(c));
            let finer = arrived != c.arrived && age >= PAGES_REST;
            let must = seen.gone[nr] || self.short[nr];
            (must || late || finer || age > OLD).then_some((must, age, nr))
        };
        (0..self.grade.reach.len()).filter_map(why).max().map(|w| w.2)
    }

    fn draw_still(&mut self, nr: usize, who: &[Caster], arrived: u64) {
        let memory = &self.memory;
        let seeds: Vec<u32> = who.iter().filter(|c| memory.drawn(c) >> nr & 1 != 0).map(|c| c.thing).collect();
        self.add(nr, nr * 2, seeds);
        if let Some(c) = &mut self.all[nr] {
            (c.drawn, c.arrived) = (self.turn, arrived);
            self.wood.draw(nr * 2, c, self.work.sights.last());
        }
        self.short[nr] = false;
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
        let sight = SightGpu {
            vp: f.matrix().to_cols_array(),
            sides: f.sides().map(|s| s.to_array()),
            to_light: f.sun.extend(0.0).to_array(),
            mid: self.hearts[nr].into(),
            reach: f.roams(),
            texel: f.texel * FINE * self.rough[slot],
            spread: self.sun_radius * BLURRED * self.rough[slot],
            corner: f.corner(self.grade.size),
        };
        self.work.add((slot, self.rough[slot]), sight, &seeds);
    }
    fn table(&self, cmd: &Cmd, lamps: usize) -> u64 {
        let tex = |slot: usize| self.maps[slot].as_ref().map_or(u32::MAX, |m| m.tex);
        let row = |(nr, c): (usize, &Cascade)| {
            let [across, down, near] = c.fit.on_map().map(|r| r.to_array());
            CascadeGpu {
                across,
                down,
                near,
                busy: c.busy,
                heart: self.hearts[nr].into(),
                texel: c.fit.texel,
                reach: c.fit.reach,
                range: c.fit.range(),
                still: tex(nr * 2),
                moving: tex(nr * 2 + 1),
            }
        };
        let mut rows: Vec<_> = self.all.iter().enumerate().filter_map(|(nr, c)| Some(row((nr, c.as_ref()?)))).collect();
        let (size, soft, count) = (self.grade.size, self.grade.soft as u32, rows.len() as u32);
        let mut l = self.lamps.table(lamps, |k, face| tex(SUN + k * IMAGES + face));
        if count == 0 && l.maps.is_empty() {
            return 0;
        }
        rows.extend(rows.is_empty().then(CascadeGpu::zeroed));
        l.maps.extend(l.maps.is_empty().then(LampMapGpu::zeroed));
        l.faces.extend(l.faces.is_empty().then(LampFaceGpu::zeroed));
        let (maps, lamps) = (cmd.data(&rows), cmd.data(&l.maps));
        let (of_lamp, faces) = (cmd.data(&l.of), cmd.data(&l.faces));
        cmd.data(&[ShadesGpu { maps, lamps, of_lamp, faces, count, size, soft, pad: 0 }])
    }

    pub(super) fn record(&mut self, cmd: &mut Cmd, x: &Ctx, asks: &Buffer, depth: u32, now: u64) -> Result<bool> {
        let covered = self.roofs.record(cmd, x, &self.steps, (asks, depth))?;
        let w = std::mem::take(&mut self.work);
        let Some(first) = w.slots.first() else { return Ok(covered) };
        let map = |k: usize| self.maps[w.slots.get(k).unwrap_or(first).0].as_ref();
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
    pub(super) fn woods(&mut self, cmd: &mut Cmd, x: &Ctx, sheets: u64) -> Result<()> {
        self.wood.record(cmd, x, &self.maps, sheets)
    }
}

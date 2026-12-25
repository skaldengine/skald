//! Eine Stadt: Menschen mit Bedürfnissen und Tagesplänen, Häuser, die wohnen und arbeiten lassen, Karren, Preise.
//! Niemand schaut in jedem Schritt auf die Uhr: Jeder nennt den Schritt, in dem sich bei ihm etwas ändert.
pub(crate) mod chain;
pub mod col;
mod day;
mod depot;
mod fire;
mod firm;
mod group;
mod haul;
mod home;
mod jobs;
mod life;
mod market;
mod mirror;
mod paste;
mod piece;
mod place;
mod plan;
mod sick;
mod start;
mod street;
pub(crate) mod stuck;
mod supply;
mod travel;
pub mod undo;
mod wheel;
mod why;
mod works;
mod zone;

pub use group::Group;
pub use market::{Books, Flow};
pub use paste::Trial;
pub use piece::Piece;
pub use place::{Fit, Plan};
pub use stuck::Stuck;
pub use travel::TURNS;
pub use works::{Lists, Works};

use crate::{
    chance::Dice,
    clock::Clock,
    desc::{PeopleDesc, SimDesc},
    roads::{Roads, Routes, Traffic},
    rule::{Happening, Stage},
    table::{Id, X, Z},
};
use anyhow::Result;
use col::*;
use glam::Vec2;
use std::sync::Arc;
use wheel::Wheel;

/// Zeit dieses Schrittes, damit niemand rechnen muss
#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    pub tick: u32,
    pub hour: f32,
    /// Sekunden je Schritt
    pub dt: f32,
    pub per_hour: u32,
    pub per_day: u32,
    /// Tage je Jahr
    pub year: f32,
}
pub struct Town {
    pub desc: SimDesc,
    pub people: PeopleDesc,
    pub list: Lists,
    pub roads: Roads,
    pub routes: Routes,
    pub traffic: Traffic,
    pub books: Books,
    wheels: [Wheel; 2],
    /// Je Haus, sortiert nach Zeilen
    pub residents: Vec<Vec<u32>>,
    pub staff: Vec<Vec<u32>>,
    pub inside: Vec<Vec<u32>>,
    pub carts: Vec<Vec<u32>>,
    /// Häuser je Kennwort und je Ware, die sie herstellen, bereithalten oder verkaufen
    tagged: Vec<Group>,
    makers: Vec<Group>,
    shops: Vec<Group>,
    pub all: Group,
    /// Häuser haben sich geändert: Gruppen neu, Leitungen neu
    stale: bool,
    /// Zählt hoch, wenn ein Haus entsteht oder verschwindet
    pub changed: u32,
    pub now: Now,
    pub undo: undo::Log,
    pub events: Vec<Happening>,
    /// Zone je Zelle plus eins, 0 = keine
    pub zones: Vec<u8>,
    /// Offene Stellen, stündlich gezählt
    vacant: Vec<u32>,
    burning: Vec<u32>,
    /// Häuser, die noch in keiner Gruppe stehen
    fresh_built: Vec<u32>,
    pub wind: Vec2,
    /// Nanosekunden: Menschen, Karren, Häuser, Übriges
    pub spent: [u64; 4],
}
impl Town {
    pub fn new(desc: &SimDesc, clock: &Clock, stage: &Stage) -> Result<Self> {
        let mut list = Lists::new(desc);
        list.houses(desc, stage)?;
        let carts = desc.carts.clone().unwrap_or_default();
        let roads = Roads::new(&stage.ground, desc.road.clone().into_iter().collect());
        let mut t = Self {
            people: desc.people.clone().unwrap_or_default(),
            traffic: Traffic::new(carts.length, stage.tick),
            books: Books::new(&list, desc.start.money.unwrap_or(5000.0)),
            desc: desc.clone(),
            routes: Routes::default(),
            wheels: Default::default(),
            residents: vec![],
            staff: vec![],
            inside: vec![],
            carts: vec![],
            tagged: vec![Group::default(); list.tags.len()],
            makers: vec![Group::default(); list.goods.len()],
            shops: vec![Group::default(); list.goods.len()],
            all: Group::default(),
            stale: true,
            changed: 0,
            now: Now::default(),
            undo: undo::Log::default(),
            events: vec![],
            zones: vec![0; stage.ground.cells()],
            vacant: vec![],
            burning: vec![],
            fresh_built: vec![],
            wind: Vec2::ZERO,
            spent: [0; 4],
            list,
            roads,
        };
        t.look_at(clock);
        Ok(t)
    }
    fn look_at(&mut self, c: &Clock) {
        self.now = Now {
            tick: c.tick,
            hour: c.hour(),
            dt: c.desc.tick,
            per_hour: (c.per_hour().round() as u32).max(1),
            per_day: c.per_day(),
            year: c.desc.year,
        };
    }
    /// Ein Schritt. Die Reihenfolge steht fest, darum ist das Ergebnis immer dasselbe
    pub fn step(&mut self, s: &mut Stage, clock: &Clock) {
        self.look_at(clock);
        let now = self.now;
        let mut at = skald_work::Instant::now();
        let mut lap = |k: usize, spent: &mut [u64; 4]| {
            spent[k] = at.elapsed().as_nanos() as u64;
            at = skald_work::Instant::now();
        };
        self.fresh(s);
        self.let_go(s);
        lap(3, &mut self.spent);
        self.hunger(s);
        let t = &s.tables[PEOPLE];
        for r in self.wheels[0].due(now.tick, t.u(UNTIL), t.live()) {
            self.wake(s, r as usize);
        }
        for r in (now.tick % now.per_day..s.tables[PEOPLE].rows() as u32).step_by(now.per_day as usize) {
            if s.tables[PEOPLE].is_live(r as usize) {
                self.birthday(s, r as usize);
            }
        }
        lap(0, &mut self.spent);
        let t = &s.tables[CARTS];
        for r in self.wheels[1].due(now.tick, t.u(UNTIL), t.live()) {
            self.drive(s, r as usize);
        }
        lap(1, &mut self.spent);
        for r in (now.tick % now.per_hour..s.tables[HOUSES].rows() as u32).step_by(now.per_hour as usize) {
            if s.tables[HOUSES].is_live(r as usize) {
                self.business(s, r as usize);
            }
        }
        lap(2, &mut self.spent);
        self.burn(s);
        self.smoke(s);
        // Was die ganze Stadt betrifft, verteilt über die Stunde
        let part = |k: u32| now.tick % now.per_hour == now.per_hour * k / 8;
        if part(1) {
            self.prices(s);
        }
        if part(2) {
            self.infect(s);
        }
        if part(3) {
            self.feed(s);
            self.count_coming(s);
        }
        if part(4) {
            self.count_vacant(s);
            self.arrivals(s);
        }
        if part(5) {
            self.grow(s);
        }
        if part(6) {
            self.traffic.calm();
        }
        if self.now.tick % 8 == 0 && self.traffic.jam.iter().any(|j| *j > 2.0) {
            self.congest();
        }
        self.spent[3] += at.elapsed().as_nanos() as u64;
    }
    /// Wen eine Regel fortnimmt: Bett, Arbeit, Geld und Karren gehen mit
    fn let_go(&mut self, s: &mut Stage) {
        if s.leaving.is_empty() {
            return;
        }
        for (t, id) in std::mem::take(&mut s.leaving) {
            match (t, s.tables[t].at(id)) {
                (PEOPLE, Some(r)) => self.die(s, r, "died"),
                (HOUSES, Some(h)) => self.take_down(s, h),
                _ => {}
            }
        }
        self.fresh(s);
    }
    /// Staus in die Wege einrechnen, reihum
    fn congest(&mut self) {
        let k = self.desc.carts.as_ref().map_or(3.0, |c| c.speed);
        for (e, j) in self.routes.extra.iter_mut().zip(&self.traffic.jam) {
            *e = j * k;
        }
        let n = (self.roads.segs.len() as u32 * 8).div_ceil(self.now.per_hour) as usize;
        self.routes.refresh(&self.roads, n);
    }
    pub(crate) fn dice(&self, s: &Stage, salt: u32) -> Dice {
        Dice::new(s.seed, self.now.tick, salt)
    }
    pub fn works(&self, s: &Stage, house: usize) -> &Works {
        &self.list.works[s.tables[HOUSES].u(KIND)[house] as usize]
    }
    /// Dasselbe zum Behalten, während sich die Stadt ändert
    pub(crate) fn works_of(&self, s: &Stage, house: usize) -> Arc<Works> {
        self.list.works[s.tables[HOUSES].u(KIND)[house] as usize].clone()
    }
    pub(crate) fn tell(&mut self, s: &Stage, name: &str, table: usize, row: usize) {
        let t = &s.tables[table];
        let (id, x, z) = (t.id(row), t.f(X)[row], t.f(Z)[row]);
        self.events.push(Happening { name: name.into(), table, id, x, z, count: 1.0 });
    }
    /// Haus, auf das eine Spalte zeigt
    #[inline]
    pub(crate) fn house(&self, s: &Stage, table: usize, row: usize, col: usize) -> Option<usize> {
        s.tables[HOUSES].at(Id(s.tables[table].u(col)[row]))
    }
    pub(crate) fn at(&self, s: &Stage, table: usize, row: usize) -> Vec2 {
        Vec2::new(s.tables[table].f(X)[row], s.tables[table].f(Z)[row])
    }
    fn ring(&mut self, s: &mut Stage, table: usize, row: usize, tick: u32) {
        let tick = tick.max(self.now.tick + 1);
        s.tables[table].u_mut(UNTIL)[row] = tick;
        self.wheels[(table == CARTS) as usize].add(row, tick);
    }
}
/// In eine sortierte Liste
pub(crate) fn put_in(v: &mut Vec<u32>, x: usize) {
    if let Err(k) = v.binary_search(&(x as u32)) {
        v.insert(k, x as u32);
    }
}
pub(crate) fn take_out(v: &mut Vec<u32>, x: usize) {
    if let Ok(k) = v.binary_search(&(x as u32)) {
        v.remove(k);
    }
}

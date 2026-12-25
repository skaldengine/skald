//! Die ganze Simulation und die Reihenfolge eines Schrittes. Der Aufbau aus der Beschreibung steht in `setup.rs`.
mod setup;

use crate::{
    clock::Clock,
    desc::{KindDesc, SimDesc},
    factory::Factory,
    flow::{self, Field, GoalDesc, Mover, Order},
    ground::{Flat, LAYERS, Land, STEEP, WALK},
    layer::Layer,
    rule::{Ask, CELLS, Happening, Rule, Stage},
    series::Series,
    table::Id,
    together::Past,
    town::Town,
};
use anyhow::{Context, Result, bail, ensure};
use glam::Vec2;
use skald_work::Instant;
use std::sync::Arc;

/// Eine eigene Art und wie sie sich bewegt
#[derive(Clone, Debug)]
pub struct Kind {
    pub table: usize,
    pub desc: KindDesc,
    pub mover: Option<Mover>,
}
#[derive(Clone, Debug)]
struct Goal {
    desc: GoalDesc,
    ask: Option<Ask>,
    period: u32,
}
/// Nanosekunden je Teil des letzten Schrittes
#[derive(Clone, Copy, Debug, Default)]
pub struct Spent {
    pub rules: u64,
    pub layers: u64,
    pub goals: u64,
    pub walk: u64,
    pub town: u64,
    pub factory: u64,
}
pub struct Sim {
    pub desc: SimDesc,
    pub stage: Stage,
    pub clock: Clock,
    pub layers: Vec<Layer>,
    pub kinds: Vec<Kind>,
    pub rules: Vec<Rule>,
    goals: Vec<Goal>,
    pub orders: Vec<Option<Order>>,
    /// Tempo je Zelle, siehe [`flow::open`]
    pub open: Vec<f32>,
    /// Seit dem letzten Abholen geschehen
    pub events: Vec<Happening>,
    pub series: Series,
    asks: Vec<(String, Ask)>,
    /// Richtung mal Stärke, von außen
    pub wind: Vec2,
    pub spent: Spent,
    pub town: Option<Town>,
    pub factory: Option<Factory>,
    /// Regeln fragen, wo Menschen und Karren gerade sind: jeden Schritt nachsehen
    follow: bool,
    /// Andere rechnen mit: Was befohlen wird, steht hier, bis sie es wissen
    pub(crate) past: Option<Past>,
    /// Diese hier rechnet mit, was ein anderer befiehlt
    pub(crate) led: bool,
    /// Was beim Laden eines älteren Spielstands keinen Platz mehr fand, je ein Satz
    pub lost: Vec<String>,
}

impl Sim {
    pub fn new(desc: SimDesc, land: &dyn Land, seed: u64) -> Result<Self> {
        let mut s = Self::empty(desc, land, seed)?;
        s.populate()?;
        if let Some(t) = &mut s.town {
            t.start(&mut s.stage)?;
            t.places(&mut s.stage, None);
        }
        if let Some(f) = &mut s.factory {
            f.start(&mut s.stage, &s.desc)?;
        }
        s.note();
        Ok(s)
    }
    pub fn blank(&mut self) {
        let Ok(mut new) = Self::empty(self.desc.clone(), &Flat, self.stage.seed) else { return };
        for c in 0..LAYERS {
            let (to, from) = (new.stage.tables[CELLS].f_mut(c), self.stage.tables[CELLS].f(c));
            if to.len() == from.len() {
                to.copy_from_slice(from);
            }
        }
        new.reopen();
        new.aim_all();
        *self = new;
    }
    /// Wo man gehen kann, hat sich geändert
    pub(crate) fn reopen(&mut self) {
        let c = &self.stage.tables[CELLS];
        self.open = flow::open(c.f(STEEP), c.f(WALK));
    }
    pub(crate) fn aim_all(&mut self) {
        (0..self.goals.len()).for_each(|k| self.aim(k));
    }
    pub(crate) fn order(&self, to: Vec2, many: u32) -> Order {
        let g = self.stage.ground;
        Order { to, many, field: Arc::new(Field::new(&g, &self.open, &[g.at(to.x, to.y) as u32])) }
    }
    /// Das Feld zu einem Ziel neu rechnen
    fn aim(&mut self, k: usize) {
        let g = self.stage.ground;
        let mut to: Vec<u32> = self.goals[k].desc.pos.iter().map(|p| g.at(p[0], p[2]) as u32).collect();
        if let Some(a) = &self.goals[k].ask {
            let v = self.stage.values(a);
            to.extend(v.iter().enumerate().filter(|v| *v.1 != 0.0).map(|v| v.0 as u32));
        }
        self.stage.flows[k].field = Arc::new(Field::new(&g, &self.open, &to));
    }
    /// Diese hier sollen dorthin gehen
    pub fn send(&mut self, table: usize, rows: &[usize], to: Vec2) -> Result<()> {
        let Some(k) = self.kinds.iter().find(|k| k.table == table && k.mover.is_some()) else {
            bail!("'{}' cannot be sent: it has no speed", self.stage.tables[table].name);
        };
        let table = k.table;
        ensure!(to.is_finite(), "this is no place to go to");
        self.halt(table, rows);
        self.recount();
        let new = Some(self.order(to, rows.len() as u32));
        let slot = self.orders.iter().position(|o| o.as_ref().is_none_or(|o| o.many == 0));
        let slot = slot.unwrap_or_else(|| {
            self.orders.push(None);
            self.orders.len() - 1
        });
        self.orders[slot] = new;
        rows.iter().for_each(|r| self.stage.tables[table].u_mut(flow::ORDER)[*r] = slot as u32 + 1);
        Ok(())
    }
    /// Wer unterwegs verschwand, folgt keinem Befehl mehr. Folgt ihm niemand, wird sein Platz wieder frei
    fn recount(&mut self) {
        let mut many = vec![0; self.orders.len()];
        for k in self.kinds.iter().filter(|k| k.mover.is_some()) {
            let t = &self.stage.tables[k.table];
            let own = t.each().filter_map(|r| (t.u(flow::ORDER)[r] as usize).checked_sub(1));
            own.for_each(|o| many.iter_mut().skip(o).take(1).for_each(|n| *n += 1));
        }
        for (o, n) in self.orders.iter_mut().zip(many) {
            match o {
                Some(o) if n > 0 => o.many = n,
                _ => *o = None,
            }
        }
    }
    pub fn halt(&mut self, table: usize, rows: &[usize]) {
        if self.kinds.iter().any(|k| k.table == table && k.mover.is_some()) {
            for r in rows {
                let o = std::mem::take(&mut self.stage.tables[table].u_mut(flow::ORDER)[*r]) as usize;
                if let Some(Some(o)) = self.orders.get_mut(o.wrapping_sub(1)) {
                    o.many = o.many.saturating_sub(1);
                }
            }
        }
    }
    /// Ein Bild weiter. Gibt die Zahl der Schritte zurück
    pub fn advance(&mut self, dt: f32) -> u32 {
        let n = self.clock.due(dt);
        (0..n).for_each(|_| self.step());
        n
    }
    /// Ein Schritt
    pub fn step(&mut self) {
        self.clock.tick += 1;
        self.stage.now = self.clock.now();
        let t = Instant::now();
        for r in &mut self.rules {
            r.run(&mut self.stage, &mut self.events);
        }
        let t = lap(&mut self.spent.rules, t);
        let (g, tick) = (self.stage.ground, self.clock.tick);
        for l in &self.layers {
            l.step(&g, self.stage.tables[CELLS].f_mut(l.col), tick, self.stage.tick, self.wind);
        }
        let t = lap(&mut self.spent.layers, t);
        for k in 0..self.goals.len() {
            let p = self.goals[k].period;
            // Nicht alle im selben Schritt
            if p > 0 && (tick + k as u32 * 7) % p == 0 {
                self.aim(k);
            }
        }
        let t = lap(&mut self.spent.goals, t);
        for k in &self.kinds {
            let dt = self.stage.tick;
            flow::age(&mut self.stage.tables[k.table], dt);
            let Some(m) = &k.mover else { continue };
            if m.apart {
                self.stage.spot(k.table, (m.radius * 2.6).max(1.0));
            }
            let s = &self.stage.spots[k.table];
            flow::walk(&mut self.stage.tables[k.table], m, &g, &self.open, s, &mut self.orders, dt);
        }
        let t = lap(&mut self.spent.walk, t);
        if let Some(town) = &mut self.town {
            town.wind = self.wind;
            town.step(&mut self.stage, &self.clock);
            let turn = tick as usize % crate::town::TURNS;
            town.places(&mut self.stage, (!self.follow).then_some(turn));
            self.events.append(&mut town.events);
        }
        let t = lap(&mut self.spent.town, t);
        if let Some(f) = &mut self.factory {
            f.step(&mut self.stage);
            self.events.append(&mut f.events);
        }
        lap(&mut self.spent.factory, t);
        if tick % self.clock.ticks(1.0).max(1) == 0 {
            self.note();
        }
        self.check();
    }
    /// Zahlen dieser Stunde festhalten
    fn note(&mut self) {
        let mut now: Vec<(String, f32)> =
            self.stage.tables[LAST_FIXED..].iter().map(|t| (t.name.clone(), t.count() as f32)).collect();
        for k in 0..self.asks.len() {
            let a = self.asks[k].1.clone();
            now.push((self.asks[k].0.clone(), self.stage.ask(&a) as f32));
        }
        if let Some(t) = &self.town {
            now.extend(t.numbers(&self.stage));
        }
        if let Some(f) = &self.factory {
            now.extend(f.numbers(&self.stage));
        }
        self.series.add(now);
    }
    pub fn table(&self, name: &str) -> Result<usize> {
        let have = || self.stage.tables.iter().map(|t| &t.name[..]).collect::<Vec<_>>().join(", ");
        let t = self.stage.tables.iter().position(|t| t.name == name);
        t.with_context(|| format!("there is no kind '{name}'. Known: {}", have()))
    }
    /// Etwas Neues, `None` = es gibt schon `most` davon
    pub fn spawn(&mut self, table: usize, at: Vec2, heading: f32) -> Option<Id> {
        let id = self.stage.tables[table].spawn()?;
        self.stage.tables[table].put(id.row(), at, heading);
        self.stage.first_values(table, &[id.row() as u32], &[]);
        Some(id)
    }
    /// Summe über alles, um zwei Läufe zu vergleichen
    pub fn checksum(&self) -> u64 {
        let mut h = self.clock.tick as u64;
        for t in &self.stage.tables {
            for (n, c) in t.cols.iter().enumerate().skip(if t.name == "cells" { LAYERS } else { 0 }) {
                for r in t.each() {
                    let b = match &c.data {
                        crate::table::Data::F(v) => v[r].to_bits(),
                        crate::table::Data::U(v) => v[r],
                    };
                    h = crate::chance::mix(h ^ (b as u64) << 8 ^ n as u64);
                }
            }
        }
        h
    }
}
/// Ab hier stehen Tabellen, deren Zeilen gezählt werden
const LAST_FIXED: usize = 1;
fn lap(to: &mut u64, from: Instant) -> Instant {
    let now = Instant::now();
    *to = (now - from).as_nanos() as u64;
    now
}

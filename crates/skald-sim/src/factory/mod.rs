//! Eine Fabrik auf einem Raster: Bänder, Greifer, Maschinen, Lager, Strom, Rohre und Wagen auf Schienen.
//!
//! Was man sieht und was gespeichert wird, steht in fünf Tabellen, siehe `col.rs`. Alles andere hier (wohin ein Band
//! führt, welcher Mast wen versorgt) folgt daraus und wird neu gerechnet, wenn gebaut wurde.
mod arms;
mod belts;
mod books;
mod build;
pub mod col;
mod grid;
mod list;
mod paste;
mod pipes;
mod place;
mod plan;
mod power;
mod rails;
mod start;
mod stuck;
pub mod undo;
mod way;
mod ways;
mod why;
mod work;
mod yard;

pub use belts::on;
pub use books::Books;
pub use col::NAMES;
pub use grid::{Grid, ahead, turn_of, wide, yaw_of};
pub use list::{List, Part, Recipe};
pub use place::{Fit, Trial};
pub use power::Power;
pub use way::Spot;
pub use ways::{LEFT, RIGHT, Ways};
pub use why::Rate;
pub use yard::Yard;

use crate::{
    desc::SimDesc,
    rule::{Happening, Stage},
    table::{X, Z},
};
use col::*;
use pipes::Pipes;
use rails::Rails;
use undo::Log;

const EVERYTHING: u8 = u8::MAX;

fn bit(table: usize) -> u8 {
    1 << table
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Derived {
    pub ways: u32,
    pub power: u32,
    pub pipes: u32,
    pub rails: u32,
    pub hands: u32,
    pub under: u32,
}

pub struct Factory {
    pub list: List,
    pub grid: Grid,
    pub books: Books,
    pub undo: Log,
    pub events: Vec<Happening>,
    pub power: Power,
    ways: Ways,
    pipes: Pipes,
    rails: Rails,
    /// Je Greifer, was er hinten und vorn erreicht
    hands: Vec<[arms::End; 2]>,
    /// Je Maschine die Zellen des Bodens unter ihr
    under: Vec<Vec<u32>>,
    /// Steiler darf der Boden unter einem Teil nicht sein, und so viel vom Preis kommt zurück
    slope: f32,
    refund: f32,
    stale: u8,
    pub derived: Derived,
    /// Zählt hoch, wenn etwas entsteht oder verschwindet
    pub changed: u32,
    /// Schritte zwischen zwei Zählungen
    every: u32,
    /// Nanosekunden: Bänder, Greifer, Maschinen und Rohre, Wagen
    pub spent: [u64; 4],
}
impl Factory {
    pub fn new(d: &SimDesc, s: &Stage) -> Self {
        let list = List::new(d, s);
        Self {
            grid: Grid::new(d.ground().area, d.factory().cell),
            books: Books::new(list.goods.len(), d.start.money),
            undo: Log::default(),
            events: vec![],
            power: Power::default(),
            ways: Ways::default(),
            pipes: Pipes::default(),
            rails: Rails::default(),
            hands: vec![],
            under: vec![],
            slope: d.ground().slope,
            refund: d.factory().refund,
            stale: EVERYTHING,
            derived: Derived::default(),
            changed: 0,
            every: ((2.0 / s.tick).round() as u32).max(1),
            spent: [0; 4],
            list,
        }
    }
    /// Ein Schritt. Die Reihenfolge steht fest, darum ist das Ergebnis immer dasselbe
    pub fn step(&mut self, s: &mut Stage) {
        self.fresh(s);
        let mut at = skald_work::Instant::now();
        let mut lap = |k: usize, spent: &mut [u64; 4]| {
            spent[k] = at.elapsed().as_nanos() as u64;
            at = skald_work::Instant::now();
        };
        self.share_power(s);
        self.run_belts(s);
        lap(0, &mut self.spent);
        self.swing(s);
        lap(1, &mut self.spent);
        self.pump(s);
        self.work(s);
        lap(2, &mut self.spent);
        self.drive(s);
        lap(3, &mut self.spent);
    }
    /// Beim nächsten Mal alles neu ableiten
    pub fn spoil(&mut self) {
        self.stale = EVERYTHING;
    }
    /// Alles, was aus den Tabellen folgt. Es ändert nichts, wenn man es zweimal tut
    pub fn fresh(&mut self, s: &mut Stage) {
        let stale = std::mem::take(&mut self.stale);
        if stale == 0 {
            return;
        }
        let new = |tables: &[usize]| tables.iter().any(|t| stale & bit(*t) != 0);
        self.changed = self.changed.wrapping_add(1);
        self.map(s);
        if new(&[BELTS, MACHINES]) {
            self.derived.ways += 1;
            self.ways = Ways::new(&self.grid, &self.list, &mut s.tables);
        }
        if new(&[ARMS, MACHINES, LINKS]) {
            self.derived.power += 1;
            self.power = Power::new(&self.grid, &self.list, &mut s.tables);
        }
        if new(&[MACHINES, LINKS]) {
            self.derived.pipes += 1;
            self.pipes = Pipes::new(&self.grid, &self.list, &mut s.tables);
        }
        if new(&[MACHINES, LINKS, WAGONS]) {
            self.derived.rails += 1;
            self.rails = Rails::new(&self.grid, &self.list, &mut s.tables);
        }
        if new(&[BELTS, ARMS, MACHINES]) {
            self.derived.hands += 1;
            self.reach_out(s);
        }
        if new(&[MACHINES]) {
            self.derived.under += 1;
            self.under = (0..s.tables[MACHINES].rows()).map(|r| self.beneath(s, r)).collect();
        }
        self.share_power(s);
    }
    /// Wer wo steht
    fn map(&mut self, s: &Stage) {
        self.grid.clear();
        for table in [BELTS, ARMS, MACHINES, LINKS] {
            let t = &s.tables[table];
            for r in t.each() {
                let size = self.list.parts[t.u(KIND)[r] as usize].size;
                for c in self.grid.foot(t.u(CELL)[r] as usize, size, t.u(TURN)[r]) {
                    self.grid.set(c, Some((table, r)));
                }
            }
        }
    }
    /// Zellen des Bodens unter einer Maschine, die gräbt
    fn beneath(&self, s: &Stage, r: usize) -> Vec<u32> {
        let t = &s.tables[MACHINES];
        if !t.is_live(r) {
            return vec![];
        }
        let p = &self.list.parts[t.u(KIND)[r] as usize];
        if p.digs.is_empty() { vec![] } else { self.soil(s, p, t.u(CELL)[r] as usize, t.u(TURN)[r]) }
    }
    fn soil(&self, s: &Stage, p: &Part, cell: usize, turn: u32) -> Vec<u32> {
        let at = |c: usize| {
            let p = self.grid.g.mid(c);
            s.ground.at(p.x, p.y) as u32
        };
        let mut all: Vec<u32> = self.grid.foot(cell, p.size, turn).map(at).collect();
        all.sort_unstable();
        all.dedup();
        all
    }
    pub fn part(&self, s: &Stage, table: usize, row: usize) -> &Part {
        &self.list.parts[s.tables[table].u(KIND)[row] as usize]
    }
    /// Eine Zahl von einem anderen Rechner: Was auf nichts zeigt, wird 0
    pub(crate) fn sound(&self, s: &Stage, table: usize, c: usize, v: u32) -> u32 {
        let goods = self.list.goods.len() as u32;
        let ok = match (&s.tables[table].cols[c].kind, table, c) {
            (crate::table::Type::Choice(w), ..) => (v as usize) < w.len(),
            (_, BELTS, LOAD) => (0..4).all(|k| on(v, k) <= goods),
            (_, ARMS, HAND) | (_, MACHINES, MISSING) | (_, LINKS | WAGONS, GOOD) | (_, _, ONLY) => v <= goods,
            (_, _, CELL) | (_, WAGONS, WAS) => (v as usize) < self.grid.g.cells(),
            (_, _, TURN) => v < 4,
            _ => true,
        };
        if ok { v } else { 0 }
    }
    /// Für die Zeitreihen: Geld, Auslastung, Strom und je Ware die Menge in der Minute
    pub fn numbers(&self, s: &Stage) -> Vec<(String, f32)> {
        let t = &s.tables[MACHINES];
        let (sum, n) = t.each().filter(|r| t.u(RECIPE)[*r] > 0).fold((0.0, 0), |a, r| (a.0 + t.f(BUSY)[r], a.1 + 1));
        let (_, demand, got) = self.power.sum();
        let mut out = vec![("busy".to_string(), sum / n.max(1) as f32)];
        out.push(("power".into(), if demand > 0.0 { got / demand } else { 1.0 }));
        out.extend(self.books.money.map(|m| ("money".to_string(), m as f32)));
        out.extend(self.list.goods.iter().zip(&self.books.made_rate).map(|(g, v)| (format!("rate.{g}"), *v)));
        out
    }
}

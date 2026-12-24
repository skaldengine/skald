//! Ein Strich: Seine Stellen zählen von da, wo die Karte an seinem Anfang begann, auch wenn sie unterwegs wächst.
use super::{
    Mode,
    board::Board,
    field::Field,
    grid::{Grid, area},
    ink::{Ink, Spot, Tip, low},
};
use crate::editor::Cx;
use anyhow::Result;
use skald_edit::{ThingId, json};

pub struct Line {
    map: ThingId,
    grid: Grid,
    pub mode: Mode,
    pub ink: Ink,
    pub tip: Tip,
    /// Dort liegt die linke untere Ecke dessen, womit gemalt wird
    base: Spot,
    pub field: Field,
    /// So weit wuchs die Karte seither nach links und unten
    grown: Spot,
    pub from: Spot,
    pub last: Spot,
}
/// Alle Stellen, die ein Strich von hier nach dort trifft
pub fn cells(mode: Mode, f: &Field, g: &Grid, from: Spot, to: Spot, tip: Tip) -> Vec<Spot> {
    match mode {
        Mode::Pen | Mode::Line => f.trail(from, to, tip),
        Mode::Area => area(from, to),
        Mode::Fill => g.flood(&f.net, to.0, to.1),
    }
}
/// Wo ein Stück beginnt, das sich über einen Strich wiederholt
pub fn base(mode: Mode, from: Spot, to: Spot, tip: Tip) -> Spot {
    match mode {
        Mode::Area => (from.0.min(to.0), from.1.min(to.1)),
        _ => low(from, tip.size),
    }
}
impl Line {
    pub fn new(b: &Board, mode: Mode, ink: Ink, tip: Tip, at: Spot) -> Self {
        let (grid, base) = (b.grid.clone(), base(mode, at, at, tip));
        Self { map: b.map, grid, mode, ink, tip, base, field: b.field, grown: (0, 0), from: at, last: at }
    }
    /// Malt der Strich schon, während er gezogen wird?
    pub fn is_live(&self) -> bool {
        matches!(self.mode, Mode::Pen | Mode::Fill)
    }
    /// Der erste Druck
    pub fn start(&mut self, cx: &mut Cx) -> Result<()> {
        if !self.is_live() {
            return Ok(());
        }
        let all = cells(self.mode, &self.field, &self.grid, self.from, self.from, self.tip);
        self.put(cx, &all)
    }
    /// Die Maus ist jetzt hier. `up`: und wurde losgelassen
    pub fn go(&mut self, cx: &mut Cx, to: Option<Spot>, up: bool) -> Result<()> {
        let (last, to) = (self.last, to.unwrap_or(self.last));
        self.last = to;
        if self.mode == Mode::Pen && to != last {
            let all = cells(self.mode, &self.field, &self.grid, last, to, self.tip);
            return self.put(cx, &all);
        }
        if up && !self.is_live() {
            self.base = base(self.mode, self.from, to, self.tip);
            let all = cells(self.mode, &self.field, &self.grid, self.from, to, self.tip);
            return self.put(cx, &all);
        }
        Ok(())
    }
    fn put(&mut self, cx: &mut Cx, all: &[Spot]) -> Result<()> {
        let old = self.grid.clone();
        for ((x, y), c) in self.ink.spread(self.base, all) {
            let by = self.grid.put_on(self.field.net.kind, x + self.grown.0, y + self.grown.1, c);
            self.grown = (self.grown.0 + by.0, self.grown.1 + by.1);
        }
        if self.grid == old {
            return Ok(());
        }
        let p = &mut cx.ed.docs.p;
        p.set(self.map, "rows", json!(self.grid.text()))?;
        // Rauten rücken auch, wenn rechts eine Spalte dazukommt
        let at = self.field.corner(self.grown, self.grid.size());
        if self.grid.size() != old.size() && at.distance(self.field.base) > 1e-4 {
            let round = |v: f32| (v as f64 * 1e4).round() / 1e4;
            p.set(self.map, "pos", json!([round(at.x), round(at.y)]))?;
        }
        Ok(())
    }
}

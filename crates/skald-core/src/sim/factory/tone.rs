//! Übersichten einer Fabrik: wie viel jedes Teil arbeitet, bekommt oder weitergibt. Dazu die Umrisse von Ausgewähltem
//! und von dem, was man gerade bauen will.
use super::{moving::before, *};
use crate::sim::report::ramp;
use glam::Vec2;
use skald_render::{PlanLine, rgba};
use skald_sim::{
    Factory,
    desc::PartIs,
    factory::{turn_of, wide},
    table::{X, Z},
};

/// Übersichten, die jede Fabrik hat
pub(in crate::sim) const SHOWS: [&str; 3] = ["work", "power", "flow"];
/// So viele Umrisse zugleich: Jeder Strich kostet an jedem Bildpunkt
const FRAMES: usize = 12;
const GREY: [f32; 3] = [0.35, 0.35, 0.36];
const BLUE: [f32; 3] = [0.2, 0.5, 1.0];

impl Living {
    /// Farbe eines Teils in der Übersicht, die gerade offen ist
    pub(super) fn part_tone(&self, table: usize, r: usize) -> Option<[f32; 3]> {
        let show = self.show.as_deref()?;
        let (f, s) = (self.sim.factory.as_ref()?, &self.sim.stage);
        let (p, t) = (f.part(s, table, r), &s.tables[table]);
        Some(match show {
            "work" => match table {
                MACHINES if t.u(RECIPE)[r] > 0 => ramp(t.f(BUSY)[r]),
                MACHINES if p.is == PartIs::Machine && !p.recipes.is_empty() => ramp(0.0),
                _ => GREY,
            },
            "flow" if table == BELTS => ramp(t.f(FLOW)[r] / f.list.pace(t.u(KIND)[r] as usize, s.tick)),
            "power" => match table {
                MACHINES if p.desc.gives > 0.0 => BLUE,
                MACHINES if p.desc.power > 0.0 => ramp(f.power.share(net(&f.power.machines, r))),
                ARMS if p.desc.power > 0.0 => ramp(f.power.share(net(&f.power.arms, r))),
                LINKS if p.is == PartIs::Pole => ramp(f.power.share(t.u(NET)[r])),
                _ => GREY,
            },
            "flow" => GREY,
            _ => return None,
        })
    }
    /// Umrisse am Boden: was ausgewählt ist, und was man gerade in der Hand hat, mit einem Strich nach vorn
    pub(in crate::sim) fn part_outlines(&self, out: &mut Vec<PlanLine>) {
        let Some(f) = &self.sim.factory else { return };
        let marked = self.marked.iter().map(|m| super::super::decode(*m)).filter(|m| (BELTS..=WAGONS).contains(&m.0));
        for (table, id) in marked.take(FRAMES) {
            let t = &self.sim.stage.tables[table];
            if let Some(r) = t.at(id) {
                let at = Vec2::new(t.f(X)[r], t.f(Z)[r]);
                frame(f, at, f.part(&self.sim.stage, table, r).size, t.u(TURN)[r], rgba([1.0, 0.82, 0.35], 1.0), out);
            }
        }
        let [g] = &self.ghosts[..] else { return };
        let Some(p) = f.list.parts.get(g.kind) else { return };
        let color = if g.ok { rgba([0.4, 1.0, 0.5], 1.0) } else { rgba([1.0, 0.3, 0.2], 1.0) };
        let turn = turn_of(g.yaw);
        frame(f, g.at, p.size, turn, color, out);
        if !matches!(p.is, PartIs::Pole | PartIs::Pipe | PartIs::Store) {
            let half = p.size[1] as f32 * 0.5 * f.grid.g.cell;
            let (a, b) = (before(g.at, turn, half), before(g.at, turn, half + f.grid.g.cell * 0.6));
            out.push(PlanLine { a: a.into(), b: b.into(), width: 0.08 * f.grid.g.cell, color });
        }
    }
}
/// Auf einem Rechner, der nur zusieht, kann die Liste kürzer sein
fn net(all: &[u32], r: usize) -> u32 {
    all.get(r).copied().unwrap_or(0)
}
fn frame(f: &Factory, at: Vec2, size: [u32; 2], turn: u32, color: u32, out: &mut Vec<PlanLine>) {
    let [a, b] = wide(size, turn);
    let half = Vec2::new(a as f32, b as f32) * 0.5 * f.grid.g.cell;
    let c = [Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0)];
    let c = c.map(|c| at + c * half);
    let line = |k: usize| PlanLine { a: c[k].into(), b: c[(k + 1) % 4].into(), width: 0.04, color };
    out.extend((0..4).map(line));
}

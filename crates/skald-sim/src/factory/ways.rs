//! Wohin jedes Band seine Waren gibt, und in welcher Reihenfolge sie dran sind: vorn zuerst, damit ein volles Band
//! als Ganzes weiterrückt. Neu gerechnet, wenn gebaut wurde.
use super::{Grid, List, col::*};
use crate::{desc::PartIs, table::Table};

/// Von wo etwas auf ein Band kommt, auch in MOVED. 0 = es blieb liegen
pub const BEHIND: u32 = 1;
pub const LEFT: u32 = 2;
pub const RIGHT: u32 = 3;

/// Ein Ende: Tabelle 0 = hier geht nichts hinaus
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Exit {
    pub table: usize,
    pub row: usize,
    pub code: u32,
    pub slot: u32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Way {
    /// Vorn, links, rechts. Nur eine Weiche hat mehr als das erste
    pub outs: [Exit; 3],
    pub period: u32,
    pub splits: bool,
    /// Von links und von rechts, aber nicht von hinten: Sie wechseln sich ab
    pub tee: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Ways {
    pub all: Vec<Way>,
    pub order: Vec<u32>,
    /// Offene Maschinen und Lager, die auf ein Band davor geben
    pub spouts: Vec<(usize, Exit)>,
}
impl Ways {
    pub fn new(g: &Grid, list: &List, tables: &mut [Table]) -> Self {
        pair(g, list, &mut tables[BELTS]);
        let all: &[Table] = tables;
        let mut w = Self { all: vec![Way::default(); all[BELTS].rows()], ..Self::default() };
        let t = &all[BELTS];
        for r in t.each() {
            let p = &list.parts[t.u(KIND)[r] as usize];
            let (cell, turn, pair) = (t.u(CELL)[r] as usize, t.u(TURN)[r], t.u(PAIR)[r]);
            let way = &mut w.all[r];
            (way.period, way.splits) = (p.period, p.is == PartIs::Splitter);
            let out = |dir: u32| exit(g, list, all, cell, dir & 3);
            match p.is {
                PartIs::Splitter => way.outs = [out(turn), out(turn + 1), out(turn + 3)],
                // Hinein und drüben wieder heraus, unter allem hindurch
                PartIs::Tunnel if pair & 1 == 0 => {
                    if pair != 0 {
                        way.outs[0] = Exit { table: BELTS, row: (pair >> 1) as usize - 1, code: BEHIND, slot: 0 };
                    }
                }
                _ => way.outs[0] = out(turn),
            }
        }
        let m = &all[MACHINES];
        for r in m.each() {
            let p = &list.parts[m.u(KIND)[r] as usize];
            if !p.desc.open {
                continue;
            }
            for (cell, dir) in g.rim(m.u(CELL)[r] as usize, p.size, m.u(TURN)[r]) {
                let Some((BELTS, b)) = g.at(cell) else { continue };
                let away = t.u(TURN)[b] == dir && list.parts[t.u(KIND)[b] as usize].is == PartIs::Belt;
                if away {
                    w.spouts.push((r, Exit { table: BELTS, row: b, code: BEHIND, slot: 0 }));
                }
            }
        }
        let from = w.sources();
        for (r, f) in from.iter().enumerate() {
            w.all[r].tee = *f == 0b110;
        }
        for r in 0..w.all.len() {
            for k in 0..3 {
                let o = w.all[r].outs[k];
                if o.table == BELTS && o.code != BEHIND && [0b110, 0b011, 0b101, 0b111].contains(&from[o.row]) {
                    w.all[r].outs[k].slot = 2;
                }
            }
        }
        w.sort(t);
        let t = &mut tables[BELTS];
        t.u_mut(FROM).iter_mut().zip(from).for_each(|(to, f)| *to = f);
        w
    }
    /// Je Band ein Bit für hinten, links und rechts
    fn sources(&self) -> Vec<u32> {
        let mut from = vec![0; self.all.len()];
        let all = self.all.iter().flat_map(|w| &w.outs).chain(self.spouts.iter().map(|s| &s.1));
        all.filter(|o| o.table == BELTS).for_each(|o| from[o.row] |= 1 << (o.code - 1));
        from
    }
    /// Vom Ende her. Im Kreis beginnt es irgendwo, darum braucht ein Kreis eine Lücke, um sich zu drehen
    fn sort(&mut self, t: &Table) {
        let mut seen = vec![false; self.all.len()];
        let mut todo: Vec<(usize, usize)> = vec![];
        for r in t.each() {
            if std::mem::replace(&mut seen[r], true) {
                continue;
            }
            todo.push((r, 0));
            while let Some((r, k)) = todo.pop() {
                let Some(o) = self.all[r].outs.get(k) else {
                    self.order.push(r as u32);
                    continue;
                };
                todo.push((r, k + 1));
                if o.table == BELTS && !std::mem::replace(&mut seen[o.row], true) {
                    todo.push((o.row, 0));
                }
            }
        }
    }
}
/// Was von diesem Feld aus in dieser Richtung ankommt
fn exit(g: &Grid, list: &List, tables: &[Table], cell: usize, dir: u32) -> Exit {
    let none = Exit::default();
    let Some((table, row)) = g.step(cell, dir).and_then(|c| g.at(c)) else { return none };
    match table {
        BELTS => {
            let t = &tables[BELTS];
            let code = match (dir + 4 - t.u(TURN)[row]) & 3 {
                0 => BEHIND,
                1 => RIGHT,
                3 => LEFT,
                _ => return none,
            };
            let ok = match list.parts[t.u(KIND)[row] as usize].is {
                PartIs::Belt => true,
                PartIs::Tunnel => code == BEHIND && t.u(PAIR)[row] & 1 == 0,
                _ => code == BEHIND,
            };
            if ok { Exit { table, row, code, slot: 0 } } else { none }
        }
        MACHINES if list.parts[tables[MACHINES].u(KIND)[row] as usize].desc.open => {
            Exit { table, row, code: 0, slot: 0 }
        }
        _ => none,
    }
}
/// Tunnel zu Paaren: Wer von hinten kommt, ist der Eingang, der nächste gleiche in Reichweite der Ausgang.
/// PAIR = der andere plus eins, darunter ein Bit: Dies ist der Ausgang
fn pair(g: &Grid, list: &List, t: &mut Table) {
    t.u_mut(PAIR).fill(0);
    let is = |t: &Table, r: usize| list.parts[t.u(KIND)[r] as usize].is == PartIs::Tunnel;
    let mut all: Vec<usize> = t.each().filter(|r| is(t, *r)).collect();
    // Je Richtung vom hintersten an
    let place = |r: &usize| {
        let (c, turn) = (t.u(CELL)[*r] as i64, t.u(TURN)[*r]);
        let (x, z, w) = (c % g.g.w as i64, c / g.g.w as i64, g.g.w as i64);
        let along = [-z * w, -x, z * w, x][turn as usize & 3];
        (turn, along, c)
    };
    all.sort_by_key(place);
    for r in all {
        if t.u(PAIR)[r] != 0 {
            continue;
        }
        let (cell, turn, kind) = (t.u(CELL)[r] as usize, t.u(TURN)[r], t.u(KIND)[r]);
        let same = |n: u32| {
            let (table, o) = g.at(g.far(cell, turn, n)?)?;
            (table == BELTS && t.u(KIND)[o] == kind && t.u(TURN)[o] == turn).then_some(o)
        };
        let next = (1..=list.parts[kind as usize].desc.far() + 1).find_map(same).filter(|o| t.u(PAIR)[*o] == 0);
        if let Some(o) = next {
            t.u_mut(PAIR)[r] = (o as u32 + 1) << 1;
            t.u_mut(PAIR)[o] = (r as u32 + 1) << 1 | 1;
        }
    }
}

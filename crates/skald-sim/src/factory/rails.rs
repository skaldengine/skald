//! Schienen und Wagen. Jede Schiene führt in eine Richtung, auf jeder steht höchstens ein Wagen. Jeder sucht sich
//! selbst die nächste Haltestelle, an der es etwas zu holen gibt.
use super::{Factory, List, Yard, col::*, grid::Grid};
use crate::{
    desc::PartIs,
    rule::Stage,
    table::{HEADING, Table, X, Z},
};

/// Unerreichbar
const FAR: u32 = u32::MAX;
/// So viele Ladezeiten wartet ein Wagen darauf, voll zu werden
const PATIENCE: u32 = 8;

#[derive(Clone, Debug, Default)]
pub struct Stop {
    /// Zeile der Haltestelle und der Schiene davor
    pub at: usize,
    pub rail: usize,
    pub loads: bool,
    /// Schienen bis hierher, je Zeile
    dist: Vec<u32>,
}
#[derive(Clone, Debug, Default)]
pub struct Rails {
    /// Wohin es von jeder Schiene geht: Zeile plus eins, geradeaus, links, rechts
    next: Vec<[u32; 3]>,
    pub stops: Vec<Stop>,
    /// Wagen auf jeder Schiene, plus eins
    pub held: Vec<u32>,
    /// Was zu jeder Haltestelle schon unterwegs ist, in Stück
    coming: Vec<u32>,
}
impl Rails {
    /// Füllt auch JOINS der Schienen: 1 von hinten, 2 von links, 4 von rechts
    pub fn new(g: &Grid, list: &List, tables: &mut [Table]) -> Self {
        let t = &tables[LINKS];
        let is = |r: usize| list.parts[t.u(KIND)[r] as usize].is;
        let rails: Vec<usize> = t.each().filter(|r| matches!(is(*r), PartIs::Rail | PartIs::Switch)).collect();
        let mut v = Self { next: vec![[0; 3]; t.rows()], held: vec![0; t.rows()], ..Self::default() };
        if rails.is_empty() {
            return v;
        }
        let mut joins = vec![0u32; t.rows()];
        let mut back: Vec<Vec<u32>> = vec![vec![]; t.rows()];
        for r in &rails {
            let turn = t.u(TURN)[*r];
            let dirs: &[u32] = if is(*r) == PartIs::Switch { &[0, 1, 3] } else { &[0] };
            for (k, d) in dirs.iter().enumerate() {
                let dir = (turn + d) & 3;
                let Some((LINKS, o)) = g.step(t.u(CELL)[*r] as usize, dir).and_then(|c| g.at(c)) else { continue };
                let rel = (dir + 4 - t.u(TURN)[o]) & 3;
                // Gegen die Fahrtrichtung geht es nicht, und in eine Weiche nur von hinten
                if !rails.contains_sorted(&o) || rel == 2 || is(o) == PartIs::Switch && rel != 0 {
                    continue;
                }
                v.next[*r][k] = o as u32 + 1;
                joins[o] |= [1, 4, 0, 2][rel as usize];
                back[o].push(*r as u32);
            }
        }
        let m = &tables[MACHINES];
        for r in m.each() {
            let p = &list.parts[m.u(KIND)[r] as usize];
            if !matches!(p.is, PartIs::Load | PartIs::Unload) {
                continue;
            }
            let front = g.front(m.u(CELL)[r] as usize, p.size, m.u(TURN)[r]).and_then(|c| g.at(c));
            let Some((LINKS, rail)) = front.filter(|f| f.0 == LINKS && rails.contains_sorted(&f.1)) else { continue };
            let mut dist = vec![FAR; t.rows()];
            dist[rail] = 0;
            let mut now = vec![rail as u32];
            let mut n = 0;
            while !now.is_empty() {
                n += 1;
                let mut then = vec![];
                for o in now.iter().flat_map(|c| &back[*c as usize]) {
                    if dist[*o as usize] == FAR {
                        dist[*o as usize] = n;
                        then.push(*o);
                    }
                }
                now = then;
            }
            v.stops.push(Stop { at: r, rail, loads: p.is == PartIs::Load, dist });
        }
        for r in tables[WAGONS].each() {
            if let Some((LINKS, rail)) = g.at(tables[WAGONS].u(CELL)[r] as usize) {
                v.held[rail] = r as u32 + 1;
            }
        }
        let t = &mut tables[LINKS];
        rails.iter().for_each(|r| t.u_mut(JOINS)[*r] = joins[*r]);
        v
    }
    fn stop(&self, at: usize) -> Option<&Stop> {
        self.stops.iter().find(|s| s.at == at)
    }
    /// Die nächste Schiene auf dem Weg dorthin, ohne Ziel irgendeine
    fn onward(&self, rail: usize, to: Option<&Stop>, luck: u32) -> Option<usize> {
        let all = || self.next[rail].iter().filter(|n| **n > 0).map(|n| *n as usize - 1);
        match to {
            Some(s) => all().filter(|n| s.dist[*n] != FAR).min_by_key(|n| s.dist[*n]),
            None => all().nth(luck as usize % all().count().max(1)),
        }
    }
    /// Der nächste Halt zum Ausladen, der diese Ware noch nimmt
    fn outlet(&self, yard: &Yard, rail: usize, g: usize) -> Option<usize> {
        let ok = |s: &&Stop| !s.loads && s.dist[rail] != FAR && yard.takes(s.at, g, self.coming[s.at]);
        self.stops.iter().filter(ok).min_by_key(|s| s.dist[rail]).map(|s| s.at)
    }
    /// Der nächste Halt zum Laden, an dem sich eine Fahrt lohnt
    fn source(&self, yard: &Yard, rail: usize, holds: u32, only: u32) -> Option<usize> {
        let ok = |s: &&Stop| {
            if !s.loads || s.dist[rail] == FAR {
                return false;
            }
            let Some((g, n)) = yard.most(s.at, only) else { return false };
            let least = (holds.min(yard.holds(s.at)) / 2).max(1);
            n >= self.coming[s.at] + least && self.outlet(yard, s.rail, g).is_some()
        };
        self.stops.iter().filter(ok).min_by_key(|s| s.dist[rail]).map(|s| s.at)
    }
}
trait Sorted {
    fn contains_sorted(&self, r: &usize) -> bool;
}
impl Sorted for Vec<usize> {
    fn contains_sorted(&self, r: &usize) -> bool {
        self.binary_search(r).is_ok()
    }
}
impl Yard<'_> {
    pub fn holds(&self, r: usize) -> u32 {
        self.list.parts[self.m.u(KIND)[r] as usize].desc.holds
    }
    /// Lädt dieser Halt noch mehr davon aus, wenn so viel schon unterwegs ist?
    fn takes(&self, r: usize, g: usize, coming: u32) -> bool {
        let only = self.m.u(ONLY)[r];
        (only == 0 || only == g as u32 + 1) && self.m.u(MADE)[r] + coming < self.holds(r)
    }
    /// Die Ware, von der hier am meisten liegt
    fn most(&self, r: usize, only: u32) -> Option<(usize, u32)> {
        let all = (0..self.list.goods.len()).filter(|g| only == 0 || only == *g as u32 + 1);
        all.map(|g| (g, self.stock(r, g))).filter(|n| n.1 > 0).max_by_key(|n| (n.1, usize::MAX - n.0))
    }
}
impl Factory {
    pub(super) fn drive(&mut self, s: &mut Stage) {
        if s.tables[WAGONS].count() == 0 {
            return;
        }
        let tick = s.now.tick;
        let (low, high) = s.tables.split_at_mut(LINKS);
        let (links, t) = high.split_at_mut(1);
        let t = &mut t[0];
        let mut yard = Yard { list: &self.list, m: &mut low[MACHINES], books: &mut self.books };
        let v = &mut self.rails;
        v.coming.clear();
        v.coming.resize(yard.m.rows(), 0);
        for r in t.each() {
            if let Some(to) = (t.u(TO)[r] as usize).checked_sub(1).filter(|to| *to < v.coming.len()) {
                let n = if t.u(TASK)[r] == FETCHES || t.u(TASK)[r] == LOADS {
                    self.list.parts[t.u(KIND)[r] as usize].desc.holds
                } else {
                    t.u(AMOUNT)[r]
                };
                v.coming[to] += n;
            }
        }
        for r in 0..t.rows() {
            if !t.is_live(r) {
                continue;
            }
            let p = &self.list.parts[t.u(KIND)[r] as usize];
            let Some((LINKS, rail)) = self.grid.at(t.u(CELL)[r] as usize) else { continue };
            let task = t.u(TASK)[r];
            if task == LOADS || task == UNLOADS {
                if tick >= t.u(LEAVES)[r] {
                    serve(v, &mut yard, t, r, rail, tick);
                }
                continue;
            }
            if tick < t.u(CAME)[r] + p.period {
                continue;
            }
            // Wer steht, weil es vorn nicht weitergeht, fragt nicht jedes Mal von neuem
            let ask = tick == t.u(CAME)[r] + p.period || (tick + r as u32) % 16 == 0;
            if task == ROAMS && ask {
                let to = if t.u(AMOUNT)[r] > 0 {
                    v.outlet(&yard, rail, t.u(GOOD)[r] as usize - 1).map(|o| (BRINGS, o, t.u(AMOUNT)[r]))
                } else {
                    v.source(&yard, rail, p.desc.holds, t.u(ONLY)[r]).map(|o| (FETCHES, o, p.desc.holds))
                };
                if let Some((task, to, n)) = to {
                    (t.u_mut(TASK)[r], t.u_mut(TO)[r]) = (task, to as u32 + 1);
                    v.coming[to] += n;
                }
            }
            let to = (t.u(TO)[r] as usize).checked_sub(1).and_then(|to| v.stop(to));
            if t.u(TASK)[r] != ROAMS && to.is_none_or(|s| s.dist[rail] == FAR) {
                // Die Haltestelle ist weg, oder kein Weg führt mehr hin
                (t.u_mut(TASK)[r], t.u_mut(TO)[r]) = (ROAMS, 0);
                continue;
            }
            if let Some(stop) = to.filter(|s| s.rail == rail) {
                let long = self.list.parts[yard.m.u(KIND)[stop.at] as usize].period;
                t.u_mut(TASK)[r] = if t.u(TASK)[r] == FETCHES { LOADS } else { UNLOADS };
                t.u_mut(LEAVES)[r] = tick + long;
                continue;
            }
            let Some(next) = v.onward(rail, to, r as u32 + t.u(CAME)[r]).filter(|n| v.held[*n] == 0) else { continue };
            (v.held[rail], v.held[next]) = (0, r as u32 + 1);
            let l = &links[0];
            let (was, turn) = (t.u(CELL)[r], t.u(TURN)[r]);
            let back = self.grid.toward(was as usize, t.u(WAS)[r] as usize).unwrap_or((turn + 2) & 3);
            (t.u_mut(WAS)[r], t.u_mut(WAS_BACK)[r], t.u_mut(CAME)[r]) = (was, back, tick);
            (t.u_mut(CELL)[r], t.u_mut(TURN)[r]) = (l.u(CELL)[next], l.u(TURN)[next]);
            for c in [X, Z, HEADING] {
                t.f_mut(c)[r] = l.f(c)[next];
            }
        }
    }
}
/// An der Haltestelle: laden, bis er voll ist oder nichts mehr kommt, oder ausladen, bis er leer ist
fn serve(v: &mut Rails, yard: &mut Yard, t: &mut Table, r: usize, rail: usize, tick: u32) {
    let at = (t.u(TO)[r] as usize).wrapping_sub(1);
    let gone = v.stop(at).is_none_or(|s| s.rail != rail);
    let part = |t: &Table| &yard.list.parts[t.u(KIND)[r] as usize];
    let holds = part(t).desc.holds;
    if gone {
        (t.u_mut(TASK)[r], t.u_mut(TO)[r]) = (ROAMS, 0);
        return;
    }
    let long = yard.list.parts[yard.m.u(KIND)[at] as usize].period;
    if t.u(TASK)[r] == UNLOADS {
        let g = (t.u(GOOD)[r] as usize).saturating_sub(1);
        let room = yard.holds(at).saturating_sub(yard.m.u(MADE)[at]).min(t.u(AMOUNT)[r]);
        yard.add(at, g, room);
        t.u_mut(AMOUNT)[r] -= room;
        if t.u(AMOUNT)[r] == 0 {
            (t.u_mut(TASK)[r], t.u_mut(TO)[r], t.u_mut(GOOD)[r]) = (ROAMS, 0, 0);
        } else {
            t.u_mut(LEAVES)[r] = tick + long;
        }
        return;
    }
    if t.u(AMOUNT)[r] == 0 {
        t.u_mut(GOOD)[r] = yard.most(at, t.u(ONLY)[r]).map_or(0, |m| m.0 as u32 + 1);
    }
    let good = t.u(GOOD)[r];
    if good > 0 {
        let more = yard.draw(at, good as usize - 1, holds - t.u(AMOUNT)[r].min(holds));
        t.u_mut(AMOUNT)[r] += more;
    }
    let n = t.u(AMOUNT)[r];
    let late = tick >= t.u(CAME)[r] + long * PATIENCE;
    let to = if n >= holds || late && n > 0 { v.outlet(yard, rail, good as usize - 1) } else { None };
    if let Some(to) = to {
        (t.u_mut(TASK)[r], t.u_mut(TO)[r]) = (BRINGS, to as u32 + 1);
        v.coming[to] += n;
    } else if n == 0 && late {
        (t.u_mut(TASK)[r], t.u_mut(TO)[r], t.u_mut(GOOD)[r]) = (ROAMS, 0, 0);
    } else {
        t.u_mut(LEAVES)[r] = tick + long;
    }
}

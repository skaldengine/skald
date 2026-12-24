//! Rohre: Was zusammenhängt, ist ein Netz mit einem Inhalt. Darin ist überall gleich viel, ohne Strömung.
use super::{Factory, List, col::*, grid::Grid, yard::buffer};
use crate::{desc::PartIs, rule::Stage, table::Table};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Net {
    pub links: Vec<u32>,
    pub holds: u64,
    pub amount: u64,
    /// Ware plus eins, 0 = noch nie etwas darin
    pub good: u32,
    dirty: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Pipes {
    pub nets: Vec<Net>,
    /// Netze, die eine Maschine berühren, je Zeile
    pub machines: Vec<Vec<u32>>,
}
impl Pipes {
    /// Füllt auch NET und JOINS der Rohre
    pub fn new(g: &Grid, list: &List, tables: &mut [Table]) -> Self {
        let mut p = Self { machines: vec![vec![]; tables[MACHINES].rows()], ..Self::default() };
        let is = |t: &Table, r: usize| list.parts[t.u(KIND)[r] as usize].is == PartIs::Pipe;
        let t = &tables[LINKS];
        let pipes: Vec<usize> = t.each().filter(|r| is(t, *r)).collect();
        if pipes.is_empty() {
            return p;
        }
        let rim = |t: &Table, r: usize| {
            let part = &list.parts[t.u(KIND)[r] as usize];
            g.rim(t.u(CELL)[r] as usize, part.size, t.u(TURN)[r])
        };
        let (mut net, mut joins) = (vec![0u32; t.rows()], vec![0u32; t.rows()]);
        for r in &pipes {
            if net[*r] != 0 {
                continue;
            }
            p.nets.push(Net::default());
            let k = p.nets.len();
            net[*r] = k as u32;
            let mut todo = vec![*r];
            while let Some(r) = todo.pop() {
                let n = &mut p.nets[k - 1];
                n.links.push(r as u32);
                n.holds += list.parts[t.u(KIND)[r] as usize].desc.holds as u64;
                n.amount += t.u(AMOUNT)[r] as u64;
                if n.good == 0 {
                    n.good = t.u(GOOD)[r];
                }
                for (c, dir) in rim(t, r) {
                    match g.at(c) {
                        Some((LINKS, o)) if is(t, o) => {
                            joins[r] |= 1 << dir;
                            if net[o] == 0 {
                                net[o] = k as u32;
                                todo.push(o);
                            }
                        }
                        Some((MACHINES, m)) if flows(list, &tables[MACHINES], m) => {
                            joins[r] |= 1 << dir;
                            let all = &mut p.machines[m];
                            if !all.contains(&(k as u32)) {
                                all.push(k as u32);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        for n in &mut p.nets {
            n.links.sort_unstable();
            n.amount = n.amount.min(n.holds);
            n.dirty = true;
        }
        let t = &mut tables[LINKS];
        for r in pipes {
            (t.u_mut(NET)[r], t.u_mut(JOINS)[r]) = (net[r], joins[r]);
        }
        p.level(list, t);
        p
    }
    /// Den Inhalt jedes geänderten Netzes gleichmäßig in seine Rohre schreiben
    fn level(&mut self, list: &List, t: &mut Table) {
        for n in self.nets.iter_mut().filter(|n| n.dirty) {
            n.dirty = false;
            let mut left = n.amount;
            for l in &n.links {
                let l = *l as usize;
                let holds = list.parts[t.u(KIND)[l] as usize].desc.holds as u64;
                let v = n.amount * holds / n.holds.max(1);
                left -= v;
                (t.u_mut(AMOUNT)[l], t.u_mut(GOOD)[l]) = (v as u32, n.good);
            }
            // Der Rest geht reihum, damit nichts verloren geht
            for l in &n.links {
                let l = *l as usize;
                let holds = list.parts[t.u(KIND)[l] as usize].desc.holds;
                if left > 0 && t.u(AMOUNT)[l] < holds {
                    t.u_mut(AMOUNT)[l] += 1;
                    left -= 1;
                }
            }
        }
    }
}
/// Hat diese Maschine mit etwas zu tun, das fließt?
fn flows(list: &List, m: &Table, r: usize) -> bool {
    let p = &list.parts[m.u(KIND)[r] as usize];
    let recipe = |c: &usize| {
        let c = &list.recipes[*c];
        c.from.iter().chain(&c.makes).any(|(g, _)| list.flows[*g])
    };
    p.recipes.iter().any(recipe) || p.sells.iter().zip(&list.flows).any(|(v, f)| *v > 0.0 && *f)
}
impl Factory {
    /// Maschinen saugen, was sie brauchen, und drücken hinein, was sie gemacht haben
    pub(super) fn pump(&mut self, s: &mut Stage) {
        if self.pipes.nets.is_empty() {
            return;
        }
        let (low, high) = s.tables.split_at_mut(LINKS);
        let (m, list) = (&mut low[MACHINES], &self.list);
        for (r, near) in self.pipes.machines.iter().enumerate() {
            if near.is_empty() || !m.is_live(r) {
                continue;
            }
            let p = &list.parts[m.u(KIND)[r] as usize];
            for g in (0..p.sells.len()).filter(|g| p.sells[*g] > 0.0 && list.flows[*g]) {
                let n = suck(&mut self.pipes.nets, near, g, 100);
                m.u_mut(STOCK + g)[r] += n;
                m.u_mut(MADE)[r] += n;
            }
            let Some(c) = (m.u(RECIPE)[r] as usize).checked_sub(1).map(|c| &list.recipes[c]) else { continue };
            for (g, n) in c.from.iter().filter(|f| list.flows[f.0]) {
                let want = buffer(*n).saturating_sub(m.u(STOCK + g)[r]);
                m.u_mut(STOCK + g)[r] += suck(&mut self.pipes.nets, near, *g, want);
            }
            for (g, _) in c.makes.iter().filter(|f| list.flows[f.0]) {
                let have = m.u(STOCK + g)[r];
                if have == 0 {
                    continue;
                }
                let good = *g as u32 + 1;
                let nets = &mut self.pipes.nets;
                // Erst eines, in dem es schon ist, sonst ein leeres
                let into = [good, 0].into_iter().find_map(|w| near.iter().find(|k| nets[**k as usize - 1].good == w));
                let Some(n) = into.map(|k| &mut nets[*k as usize - 1]) else { continue };
                let v = (n.holds - n.amount).min(have as u64) as u32;
                if v > 0 {
                    (n.amount, n.good, n.dirty) = (n.amount + v as u64, good, true);
                    m.u_mut(STOCK + g)[r] -= v;
                }
            }
        }
        self.pipes.level(list, &mut high[0]);
    }
}
fn suck(nets: &mut [Net], near: &[u32], g: usize, mut want: u32) -> u32 {
    let mut got = 0;
    for k in near {
        let n = &mut nets[*k as usize - 1];
        if want > 0 && n.good == g as u32 + 1 && n.amount > 0 {
            let v = n.amount.min(want as u64) as u32;
            (n.amount, n.dirty) = (n.amount - v as u64, true);
            (got, want) = (got + v, want - v);
        }
    }
    got
}

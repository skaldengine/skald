//! Strom: Masten bilden Netze, jedes hat Erzeuger und Verbraucher. Reicht er nicht, läuft alles darin langsamer.
use super::{Factory, List, col::*, grid::Grid};
use crate::{desc::PartIs, rule::Stage, table::Table};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Net {
    /// Was ohne Brennstoff kommt, und was die anderen höchstens machen
    pub free: f32,
    pub burnt: f32,
    pub demand: f32,
    /// Anteil, den Verbraucher bekommen
    pub share: f32,
    /// So stark laufen die Erzeuger mit Rezept
    pub load: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Power {
    pub nets: Vec<Net>,
    /// Netz plus eins, je Greifer und je Maschine
    pub arms: Vec<u32>,
    pub machines: Vec<u32>,
    /// Zeilen zweier Masten, zwischen denen eine Leitung hängt
    pub wires: Vec<(u32, u32)>,
}
fn root(up: &mut [u32], mut r: usize) -> usize {
    while up[r] as usize != r {
        up[r] = up[up[r] as usize];
        r = up[r] as usize;
    }
    r
}
impl Power {
    pub fn new(g: &Grid, list: &List, tables: &mut [Table]) -> Self {
        let mut p = Self::default();
        (p.arms, p.machines) = (vec![0; tables[ARMS].rows()], vec![0; tables[MACHINES].rows()]);
        if !list.poles {
            p.nets.push(Net::default());
            p.arms.fill(1);
            p.machines.fill(1);
            return p;
        }
        let t = &tables[LINKS];
        let is_pole = |r: usize| list.parts[t.u(KIND)[r] as usize].is == PartIs::Pole;
        let poles: Vec<usize> = t.each().filter(|r| is_pole(*r)).collect();
        let part = |r: usize| &list.parts[t.u(KIND)[r] as usize];
        let cell = |r: usize| t.u(CELL)[r] as usize;
        // Je zwei in Reichweite, kurze Leitungen zuerst: So hängt keine zu viel
        let mut near: Vec<(u32, u32, u32)> = vec![];
        for r in &poles {
            let far = part(*r).desc.far();
            for c in around(g, cell(*r), [1, 1], far) {
                if let Some((LINKS, o)) = g.at(c)
                    && o > *r
                    && is_pole(o)
                    && g.apart(cell(*r), cell(o)) <= far.min(part(o).desc.far())
                {
                    near.push((g.apart(cell(*r), cell(o)), *r as u32, o as u32));
                }
            }
        }
        near.sort_unstable();
        near.dedup();
        let mut up: Vec<u32> = (0..t.rows() as u32).collect();
        for (_, a, b) in near {
            let (x, y) = (root(&mut up, a as usize), root(&mut up, b as usize));
            if x != y {
                up[x.max(y)] = x.min(y) as u32;
                p.wires.push((a, b));
            }
        }
        let mut number = vec![0; t.rows()];
        let mut own = vec![0; t.rows()];
        for r in &poles {
            let top = root(&mut up, *r);
            if number[top] == 0 {
                p.nets.push(Net::default());
                number[top] = p.nets.len() as u32;
            }
            own[*r] = number[top];
            for c in around(g, cell(*r), part(*r).size, part(*r).desc.around) {
                match g.at(c) {
                    Some((ARMS, a)) if p.arms[a] == 0 => p.arms[a] = own[*r],
                    Some((MACHINES, m)) if p.machines[m] == 0 => p.machines[m] = own[*r],
                    _ => {}
                }
            }
        }
        let t = &mut tables[LINKS];
        poles.iter().for_each(|r| t.u_mut(NET)[*r] = own[*r]);
        p
    }
    /// Anteil des Stroms in diesem Netz, 0 ohne Anschluss
    #[inline]
    pub fn share(&self, net: u32) -> f32 {
        self.nets.get((net as usize).wrapping_sub(1)).map_or(0.0, |n| n.share)
    }
    pub fn load(&self, net: u32) -> f32 {
        self.nets.get((net as usize).wrapping_sub(1)).map_or(0.0, |n| n.load)
    }
    /// Angebot, Bedarf und was davon ankommt, über alle Netze
    pub fn sum(&self) -> (f32, f32, f32) {
        self.nets
            .iter()
            .fold((0.0, 0.0, 0.0), |a, n| (a.0 + n.free + n.burnt, a.1 + n.demand, a.2 + n.demand * n.share))
    }
}
/// Alle Felder in diesem Umkreis um einen Teil, eckig, samt seinen eigenen
fn around(g: &Grid, cell: usize, size: [u32; 2], n: u32) -> impl Iterator<Item = usize> + use<> {
    let (w, h, n) = (g.g.w as i64, g.g.h as i64, n as i64);
    let (x, z) = (cell as i64 % w, cell as i64 / w);
    let xs = (x - n).max(0)..(x + size[0] as i64 + n).min(w);
    let zs = (z - n).max(0)..(z + size[1] as i64 + n).min(h);
    zs.flat_map(move |z| xs.clone().map(move |x| (z * w + x) as usize))
}
impl Factory {
    /// Wie hell es ist: Strom von der Sonne, 0 bis 1
    pub(super) fn sun(hour: f32) -> f32 {
        // Von sechs bis achtzehn Uhr, mittags am meisten
        let x = ((hour - 6.0) / 12.0).clamp(0.0, 1.0);
        4.0 * x * (1.0 - x)
    }
    /// Vor allem anderen: Wer möchte in diesem Schritt Strom, und wie viel gibt es?
    pub(super) fn share_power(&mut self, s: &Stage) {
        let sun = Self::sun(s.now.hour);
        let nets = &mut self.power.nets;
        nets.iter_mut().for_each(|n| *n = Net::default());
        let net = |nets: &mut Vec<Net>, k: u32| (k as usize).checked_sub(1).filter(|k| *k < nets.len());
        let t = &s.tables[MACHINES];
        for r in t.each() {
            let p = &self.list.parts[t.u(KIND)[r] as usize];
            if p.desc.power == 0.0 && p.desc.gives == 0.0 {
                continue;
            }
            let Some(k) = net(nets, self.power.machines[r]) else { continue };
            let n = &mut nets[k];
            if [WORKS, DARK].contains(&t.u(STATE)[r]) {
                n.demand += p.desc.power;
            }
            if p.desc.gives > 0.0 {
                let much = p.desc.gives * if p.desc.sun { sun } else { 1.0 };
                if p.recipes.is_empty() {
                    n.free += much;
                } else if t.f(WORK)[r] >= 0.0 || self.list.fuelled(t, r) {
                    n.burnt += much;
                }
            }
        }
        let t = &s.tables[ARMS];
        for r in t.each() {
            let need = self.list.parts[t.u(KIND)[r] as usize].desc.power;
            if need > 0.0
                && t.u(STATE)[r] != REACHES
                && let Some(k) = net(nets, self.power.arms[r])
            {
                nets[k].demand += need;
            }
        }
        for n in nets {
            let all = n.free + n.burnt;
            n.share = if all <= 0.0 { 0.0 } else { (all / n.demand.max(1e-6)).min(1.0) };
            n.load = if n.burnt <= 0.0 { 0.0 } else { ((n.demand - n.free) / n.burnt).clamp(0.0, 1.0) };
        }
    }
}

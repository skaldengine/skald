//! Fernes als Menge: Wer weit weg geht, ist kein Ding mehr, sondern eine Zeile in einem Feld der Karte. Neu gerechnet
//! wird nur mit jedem Schritt der Simulation, dazwischen kostet er nichts. Aus, solange `quality.crowd` aus ist.
use super::{
    Living,
    draw::{GRAIN, SHADE, luck, turn},
    look::{Look, Paint},
};
use crate::world::World;
use glam::{Vec2, Vec3};
use skald_render::{Crowd, Dress, Gait, MOST_WALKERS, Walker};
use skald_sim::{
    flow::{PACE, WAS_X, WAS_Z},
    table::{HEADING, X, Z},
    town::{Town, col::*},
};
use skald_work::gather;
use std::collections::HashMap;

/// So weit bewegt sich eine Kamera, bis neu geteilt wird. Schatten reichen dafür so viel weiter
pub(super) const STEP: f32 = 6.0;

/// Wer gerade zur Menge gehört
#[derive(Default)]
pub(super) struct Far {
    crowd: Option<Crowd>,
    /// Je Aussehen, darin je Kleid. Leer: Es hat keine Modelle
    steps: Vec<Vec<Steps>>,
    /// Halbmesser des größten Modells
    reach: f32,
    /// Je Tabelle: Diese Zeilen zeichnet niemand sonst
    rows: HashMap<usize, Vec<bool>>,
    key: (u32, u32, usize),
    marked: Vec<u64>,
    /// Erste Pose einer Fabrik
    plant: Option<usize>,
    eyes: Vec<Vec3>,
}
impl Far {
    pub fn holds(&self, table: usize) -> &[bool] {
        self.rows.get(&table).map_or(&[], |r| &r[..])
    }
}
/// Welche Posen ein Aussehen zeigt und wie viele Runden ein Meter sind. Ohne eigene Posen im Gehen steht es
#[derive(Clone, Copy, Debug, PartialEq)]
struct Steps {
    walk: (usize, f32),
    load: (usize, f32),
    idle: usize,
    /// Runden je Sekunde im Stehen
    rate: f32,
}
impl Steps {
    fn new(l: &Look, paint: Option<&Paint>, gaits: &mut Vec<Gait>, models: &mut Vec<Dress>) -> Option<Self> {
        let mut add = |v: &[String], rate: f32| {
            let gait = Gait { first: models.len() as u32, count: v.len() as u32, rate, pad: 0 };
            (!v.is_empty()).then(|| {
                models.extend(v.iter().map(|m| Dress { model: m.clone(), paint: paint.cloned() }));
                gaits.push(gait);
                gaits.len() - 1
            })
        };
        let or = |v: f32, d: f32| 1.0 / if v > 0.0 { v } else { d };
        let (rate, per) = (or(l.desc.idle_time, 3.0), or(l.desc.stride, 1.4));
        let idle = add(&l.idle, rate)
            .or_else(|| add(&l.model[..l.model.len().min(1)], 0.0))
            .or_else(|| add(&l.walk[..l.walk.len().min(1)], 0.0))?;
        let walk = add(&l.walk, 0.0).map_or((idle, 0.0), |g| (g, per));
        let load = add(&l.load, 0.0).map_or(walk, |g| (g, per));
        Some(Self { walk, load, idle, rate: if l.idle.is_empty() { 0.0 } else { rate } })
    }
    /// Für jedes Kleid eigene, ohne Kleider einmal
    fn all(l: &Look, gaits: &mut Vec<Gait>, models: &mut Vec<Dress>) -> Vec<Self> {
        if l.paints.is_empty() {
            return Self::new(l, None, gaits, models).into_iter().collect();
        }
        l.paints.iter().filter_map(|p| Self::new(l, Some(p), gaits, models)).collect()
    }
}
/// Einer, der hinein soll: Zeile und, wenn man ihn sieht, sein Weg
type Found = (u32, Option<Walker>);

impl Living {
    /// Nach dem Schritt der Simulation: Wer ist weit genug weg?
    pub(super) fn part_crowd(&mut self, w: &World) {
        if !w.desk.crowd {
            if self.far.crowd.is_some() {
                self.far = Far::default();
            }
            self.fit_plant(w, None);
            return;
        }
        if self.far.crowd.is_none() {
            self.far = self.looks_of_far(w);
        }
        self.fit_plant(w, self.far.plant);
        let (tables, town) = (&self.sim.stage.tables, self.sim.town.as_ref());
        let built = town.map_or(self.plant.version, |t| t.roads.version);
        let key = (self.sim.clock.tick, built, tables.iter().map(|t| t.count()).sum::<usize>());
        let eyes: Vec<Vec3> = std::iter::once(w.cam.pos).chain(w.panes.more.iter().map(|m| m.0.pos)).collect();
        let far = &self.far;
        let still = far.eyes.len() == eyes.len() && far.eyes.iter().zip(&eyes).all(|(a, b)| a.distance(*b) < STEP);
        if still && far.key == key && far.marked == self.marked {
            return;
        }
        let mut all: Vec<Walker> = self.plant.far().to_vec();
        let mut rows = HashMap::new();
        let mut keep = |table: usize, found: Vec<Found>| {
            let mut mine = vec![false; tables[table].rows()];
            for (r, walker) in found {
                if walker.is_none() || all.len() < MOST_WALKERS {
                    mine[r as usize] = true;
                    all.extend(walker);
                }
            }
            rows.insert(table, mine);
        };
        for (k, kind) in self.sim.kinds.iter().enumerate() {
            if let (Some(l), false) = (&self.looks.kinds[k], self.far.steps[k].is_empty()) {
                keep(kind.table, self.far_kind(w, kind.table, l, &self.far.steps[k]));
            }
        }
        if let Some(t) = town.filter(|_| !self.looks.people.is_empty()) {
            keep(PEOPLE, self.far_people(w, t));
        }
        if let Some(g) = far.plant {
            self.far_goods(w, g, &mut all);
        }
        let far = &mut self.far;
        (far.key, far.eyes, far.rows) = (key, eyes, rows);
        far.marked.clone_from(&self.marked);
        if let Some(c) = &mut far.crowd {
            c.fill(all, far.reach);
        }
    }
    /// Alle Posen aller Aussehen: erst die Arten in ihrer Reihenfolge, dann Erwachsene, dann Kinder
    fn looks_of_far(&self, w: &World) -> Far {
        let (mut gaits, mut models) = (vec![], vec![]);
        let l = &self.looks;
        let all = l.kinds.iter().map(|k| k.as_ref()).chain(l.people.iter().chain(&l.children).map(Some));
        let steps = all.map(|l| l.map_or(vec![], |l| Steps::all(l, &mut gaits, &mut models))).collect();
        let plant = self.sim.factory.is_some().then(|| self.plant.poses(&mut gaits, &mut models));
        let reach = models.iter().map(|m: &Dress| w.reach_of(&m.model)).fold(1.0, f32::max);
        Far { crowd: Some(Crowd::new(gaits, models)), steps, reach, plant, ..Default::default() }
    }
    /// `None`: Er ist nah oder hervorgehoben und bleibt ein Ding. Sonst, wie viel von seiner Größe übrig ist, 0 = weg
    fn beyond(&self, w: &World, l: &Look, p: Vec3, id: u64) -> Option<f32> {
        let d = w.eye_near(p).distance(p);
        (d > SHADE + STEP && !self.is_marked(id)).then(|| l.left(d))
    }
    fn far_kind(&self, w: &World, table: usize, l: &Look, all: &[Steps]) -> Vec<Found> {
        let t = &self.sim.stage.tables[table];
        let moves = t.cols.get(WAS_X).is_some_and(|c| c.name == "was_x");
        let (x, z, yaw) = (t.f(X), t.f(Z), t.f(HEADING));
        let one = |r: usize| -> Option<Found> {
            if !t.is_live(r) {
                return None;
            }
            let high = |x: f32, z: f32| Vec3::new(x, w.ground(x, z) + l.desc.height, z);
            let b = high(x[r], z[r]);
            let left = self.beyond(w, l, b, super::code(table, t.id(r)))?;
            if left <= 0.0 {
                return Some((r as u32, None));
            }
            let a = if moves { high(t.f(WAS_X)[r], t.f(WAS_Z)[r]) } else { b };
            let (way, luck) = (Vec2::new(a.x - b.x, a.z - b.z).length(), luck(r));
            let s = &all[l.dress(luck).unwrap_or(0)];
            let (gait, phase) = if way > 0.003 {
                (s.walk.0, ((t.f(PACE)[r] - way) * s.walk.1, way * s.walk.1))
            } else {
                (s.idle, ((luck >> 20) as f32 * 0.01 * s.rate, 0.0))
            };
            let yaw = yaw[r] + l.desc.turn;
            let walker = Walker::new((a, yaw), (b, yaw), Self::size(&l.desc, luck) * left, gait, phase);
            Some((r as u32, Some(walker.looks(Self::shade(luck), l.tint(luck)))))
        };
        gather(t.rows(), GRAIN, |r, out| out.extend(r.filter_map(one)))
    }
    fn far_people(&self, w: &World, t: &Town) -> Vec<Found> {
        let (stage, kinds) = (&self.sim.stage, self.looks.kinds.len());
        let p = &stage.tables[PEOPLE];
        let one = |r: usize| -> Option<Found> {
            let edge = p.u(EDGE)[r];
            if !p.is_live(r) || edge == 0 {
                return None;
            }
            let (b, e, there) = t.walker(stage, r, 1.0)?;
            let f = self.figure(p, r);
            let look = self.looks.figure(f.look);
            let high = |p: Vec2| {
                let y = self.bridges.under(&self.sim, edge, p).unwrap_or_else(|| w.ground(p.x, p.y));
                Vec3::new(p.x, y + look.desc.height, p.y)
            };
            let b = high(b);
            let left = self.beyond(w, look, b, super::code(PEOPLE, p.id(r)))?;
            if left <= 0.0 {
                return Some((r as u32, None));
            }
            let s = self.far.steps[kinds + f.look].get(look.dress(f.luck).unwrap_or(0))?;
            let (a, d, here) = t.walker(stage, r, 0.0)?;
            let (gait, per) = if p.u(DOING)[r] == SHOPS { s.load } else { s.walk };
            let phase = ((here + f.lag()) * per, (there - here) * per);
            let to = |d: Vec2| turn(d) + look.desc.turn;
            let walker = Walker::new((high(a), to(d)), (b, to(e)), f.size * left, gait, phase);
            Some((r as u32, Some(walker.looks(Self::shade(f.luck), look.tint(f.luck)))))
        };
        gather(p.rows(), GRAIN, |r, out| out.extend(r.filter_map(one)))
    }
    /// Die Menge, wie sie in diesem Bild steht
    pub(crate) fn crowd(&self, w: &World) -> Option<Crowd> {
        let part = self.sim.clock.part();
        self.far.crowd.as_ref().filter(|c| !c.is_empty()).map(|c| c.at(part, part - self.moved, w.time as f32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn names(n: &str, k: usize) -> Vec<String> {
        (0..k).map(|i| format!("{n}_{i}")).collect()
    }
    #[test]
    fn a_look_without_poses_stands() {
        let (mut g, mut m) = (vec![], vec![]);
        let l = Look { model: names("bush", 1), ..Default::default() };
        let s = Steps::new(&l, None, &mut g, &mut m).unwrap();
        assert_eq!((s.walk, s.load, s.idle, s.rate), ((0, 0.0), (0, 0.0), 0, 0.0));
        assert_eq!(Steps::new(&Look::default(), None, &mut g, &mut m), None);
        let l = Look { walk: names("man", 8), idle: names("rest", 4), ..Default::default() };
        let s = Steps::new(&l, None, &mut g, &mut m).unwrap();
        assert_eq!((s.idle, s.walk.0, s.load.0), (1, 2, 2));
        assert_eq!((g[2].first, g[2].count, m.len()), (5, 8, 13));
        assert!((s.walk.1 - 1.0 / 1.4).abs() < 1e-6 && (g[1].rate - 1.0 / 3.0).abs() < 1e-6);
    }
    #[test]
    fn everybody_keeps_their_clothes() {
        let paint = |to: &str| Paint::new([("wool".to_string(), to.to_string())].into());
        let l = Look { walk: names("man", 8), paints: vec![paint("red"), paint("blue")], ..Default::default() };
        let (mut g, mut m) = (vec![], vec![]);
        let all = Steps::all(&l, &mut g, &mut m);
        assert_eq!((all.len(), m.len()), (2, 18));
        assert_eq!(m[0].paint, Some(l.paints[0].clone()));
        assert_eq!(m[17].paint, Some(l.paints[1].clone()));
        // Beide kommen vor, und wer welches trägt, hängt nur am Zufall
        let worn: Vec<usize> = (0..200).map(|r| l.dress(luck(r)).unwrap()).collect();
        assert!(worn.iter().filter(|k| **k == 0).count() > 60 && worn.iter().filter(|k| **k == 1).count() > 60);
    }
}

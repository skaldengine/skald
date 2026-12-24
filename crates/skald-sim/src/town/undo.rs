//! Bauen als Reihe von Schritten, die sich zurücknehmen lassen.
use super::*;
use crate::roads::Curve;
use anyhow::{bail, ensure};
use std::collections::VecDeque;

const MOST: usize = 200;

#[derive(Clone, Debug)]
pub enum Step {
    /// Haus: Art, Ort, Drehung, Kennung, 1 = gebaut, -1 = abgerissen
    House {
        kind: usize,
        at: Vec2,
        yaw: f32,
        id: Id,
        built: bool,
    },
    Road {
        kind: usize,
        curve: Curve,
        built: bool,
    },
    /// Zelle, vorher, nachher
    Zone(Vec<(u32, u8, u8)>),
}
#[derive(Clone, Debug, Default)]
pub struct Log {
    done: VecDeque<Step>,
    undone: Vec<Step>,
}
impl Log {
    fn add(&mut self, st: Step) {
        self.done.push_back(st);
        self.undone.clear();
        if self.done.len() > MOST {
            self.done.pop_front();
        }
    }
    /// Dasselbe Haus steht wieder, nur unter einer anderen Kennung: Auch die Schritte davor meinen jetzt dieses
    fn rename(&mut self, old: Id, new: Id) {
        for st in self.done.iter_mut().chain(&mut self.undone) {
            if let Step::House { id, .. } = st
                && *id == old
            {
                *id = new;
            }
        }
    }
    pub fn len(&self) -> (usize, usize) {
        (self.done.len(), self.undone.len())
    }
}
impl Town {
    pub fn build(&mut self, s: &mut Stage, kind: usize, at: Vec2, yaw: f32) -> Result<Id> {
        self.fresh(s);
        let f = self.fits(s, kind, at, yaw);
        ensure!(f.ok(), "{}", f.why);
        self.bill(s, kind, 1.0);
        let Some(h) = self.put_up(s, &f) else { bail!("there are too many buildings") };
        let id = s.tables[HOUSES].id(h);
        self.undo.add(Step::House { kind, at: f.at, yaw: f.yaw, id, built: true });
        self.tell(s, "built", HOUSES, h);
        self.fresh(s);
        Ok(id)
    }
    pub fn demolish(&mut self, s: &mut Stage, id: Id) -> Result<()> {
        let Some(h) = s.tables[HOUSES].at(id) else { bail!("this building is gone") };
        let t = &s.tables[HOUSES];
        let (kind, yaw) = (t.u(KIND)[h] as usize, t.f(crate::table::HEADING)[h]);
        self.undo.add(Step::House { kind, at: self.at(s, HOUSES, h), yaw, id, built: false });
        self.take_down(s, h);
        self.fresh(s);
        Ok(())
    }
    pub fn road(&mut self, s: &mut Stage, kind: usize, points: &[Vec2]) -> Result<Vec<u32>> {
        self.fresh(s);
        let w = self.way(s, kind, points);
        ensure!(w.why.is_empty(), "{}", w.why);
        let new = self.pave(s, kind, &w.curve)?;
        self.books.town("building", -w.money as f64);
        self.books.flow("built", -w.money);
        self.undo.add(Step::Road { kind, curve: w.curve, built: true });
        Ok(new)
    }
    pub fn demolish_road(&mut self, s: &mut Stage, seg: u32) -> Result<()> {
        ensure!(self.roads.segs.get(seg as usize).is_some_and(|s| s.live), "there is no such street");
        let g = self.roads.segs[seg as usize].clone();
        self.undo.add(Step::Road { kind: g.kind as usize, curve: g.curve, built: false });
        self.tear_up(s, &[seg]);
        Ok(())
    }
    /// Zone über eine Fläche legen, `None` löscht. Gibt die Zahl der geänderten Zellen zurück
    pub fn mark(&mut self, s: &Stage, zone: Option<usize>, area: &[Vec2]) -> usize {
        let new = zone.map_or(0, |z| z as u8 + 1);
        let all = || area.iter().copied();
        let (lo, hi) = (all().fold(Vec2::MAX, Vec2::min), all().fold(Vec2::MIN, Vec2::max));
        let near = |p: Vec2| p.cmpge(lo).all() && p.cmple(hi).all();
        let hit = |c: &usize| {
            let p = s.ground.mid(*c);
            self.zones[*c] != new && near(p) && inside(area, p)
        };
        let cells: Vec<_> = (0..self.zones.len()).filter(hit).map(|c| (c as u32, self.zones[c], new)).collect();
        cells.iter().for_each(|c| self.zones[c.0 as usize] = c.2);
        let n = cells.len();
        if n > 0 {
            self.undo.add(Step::Zone(cells));
        }
        n
    }
    pub fn undo(&mut self, s: &mut Stage) -> Result<bool> {
        let Some(st) = self.undo.done.pop_back() else { return Ok(false) };
        let st = self.apply(s, st, true)?;
        self.undo.undone.push(st);
        Ok(true)
    }
    pub fn redo(&mut self, s: &mut Stage) -> Result<bool> {
        let Some(st) = self.undo.undone.pop() else { return Ok(false) };
        let st = self.apply(s, st, false)?;
        self.undo.done.push_back(st);
        Ok(true)
    }
    /// Einen Schritt noch einmal oder rückwärts tun. Geld kommt zurück oder wird wieder fällig, wenn etwas gebaut war
    fn apply(&mut self, s: &mut Stage, st: Step, back: bool) -> Result<Step> {
        Ok(match st {
            Step::House { kind, at, yaw, id, built } => {
                let id = if built != back {
                    self.fresh(s);
                    let f = self.placed(s, kind, at, yaw);
                    // Was abgerissen wurde, kommt umsonst wieder
                    let f = if built { f } else { f.free() };
                    ensure!(f.ok(), "{}", f.why);
                    if built {
                        self.bill(s, kind, 1.0);
                    }
                    let new = self.put_up(s, &f).map(|h| s.tables[HOUSES].id(h)).unwrap_or_default();
                    self.undo.rename(id, new);
                    new
                } else {
                    if let Some(h) = s.tables[HOUSES].at(id) {
                        // Das Geld zum Anfangen geht dorthin zurück, woher es kam
                        let left = self.capital(self.works(s, h)).min(s.tables[HOUSES].f(CASH)[h]);
                        s.tables[HOUSES].f_mut(CASH)[h] -= left;
                        self.books.flow("invested", -left);
                        if built {
                            self.bill(s, kind, -1.0);
                        }
                        self.take_down(s, h);
                    }
                    id
                };
                self.fresh(s);
                Step::House { kind, at, yaw, id, built }
            }
            Step::Road { kind, curve, built } => {
                let money = (curve.len() * self.roads.kinds[kind].cost).round();
                if built != back {
                    self.pave(s, kind, &curve)?;
                } else {
                    let on = |g: &crate::roads::Seg| {
                        let c = &g.curve;
                        g.kind as usize == kind
                            && [0.25, 0.5, 0.75].iter().all(|k| curve.nearest(c.at(c.len() * k)).1 < 0.5)
                    };
                    let mine: Vec<u32> = self.roads.live().filter(|g| on(g.1)).map(|g| g.0).collect();
                    self.tear_up(s, &mine);
                }
                if built {
                    let k = if back { 1.0 } else { -1.0 };
                    self.books.town("building", (money * k) as f64);
                    self.books.flow("built", money * k);
                }
                Step::Road { kind, curve, built }
            }
            Step::Zone(cells) => {
                cells.iter().for_each(|c| self.zones[c.0 as usize] = if back { c.1 } else { c.2 });
                Step::Zone(cells)
            }
        })
    }
}
/// Liegt der Punkt in diesem Vieleck?
pub fn inside(area: &[Vec2], p: Vec2) -> bool {
    let mut yes = false;
    for (k, a) in area.iter().enumerate() {
        let b = area[(k + 1) % area.len()];
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            yes = !yes;
        }
    }
    yes
}

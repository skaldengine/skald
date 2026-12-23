//! Runden zählen: Sektoren in ihrer Reihenfolge, Zeiten auf den Bruchteil eines Schritts genau, falsche Richtung.
use super::{
    desc::Sectors,
    road::{Place, Road},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Lap {
    /// Runde, 0 = noch nicht über den Start gefahren
    pub lap: u32,
    /// Letzter gültiger Sektor
    pub sector: usize,
    /// Zeit in dieser Runde und je Sektor
    pub time: f32,
    pub sectors: Vec<f32>,
    pub best: Option<f32>,
    pub best_sectors: Vec<f32>,
    pub last: Option<f32>,
    /// Gefahrene Meter seit dem Start, ohne Abkürzungen durch Rückwärtsfahren
    pub total: f32,
    pub wrong_way: bool,
    /// Meter von der Startlinie
    along: Option<f32>,
    back: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    /// Nummer des beendeten Sektors, seine Zeit, Unterschied zur besten Runde
    Sector(usize, f32, Option<f32>),
    /// Zeit der Runde und ob sie die beste ist
    Lap(f32, bool),
}
impl Road {
    /// Grenzen der Sektoren in Metern vom Start, die erste ist 0
    pub fn sectors(&self) -> Vec<f32> {
        match &self.desc.sectors {
            Sectors::Count(n) => (0..(*n).max(1)).map(|k| k as f32 * self.len / (*n).max(1) as f32).collect(),
            Sectors::At(v) => {
                let mut out = vec![0.0];
                out.extend(v.iter().copied().filter(|v| *v > 1.0 && *v < self.len));
                out.sort_by(f32::total_cmp);
                out
            }
        }
    }
    /// Meter von der Startlinie
    pub fn from_start(&self, s: f32) -> f32 {
        if self.desc.closed { (s - self.start).rem_euclid(self.len) } else { s - self.start }
    }
}
impl Lap {
    /// Ein Schritt weiter. `forward`: Tempo entlang der Strecke
    pub fn step(&mut self, r: &Road, at: Option<Place>, forward: f32, dt: f32, mark: &mut dyn FnMut(Mark)) {
        self.time += dt;
        self.back = if forward < -2.0 { self.back + dt } else { 0.0 };
        self.wrong_way = self.back > 1.0;
        let Some(at) = at else { return };
        let now = r.from_start(at.s);
        let Some(was) = self.along.replace(now) else { return };
        let gone = r.gap(was, now);
        if gone.abs() > 60.0 {
            return;
        }
        self.total += gone;
        let ends = r.sectors();
        let next = if self.lap == 0 { 0 } else { (self.sector + 1) % ends.len() };
        // Am Ende einer Etappe liegt das Ziel, bei einem Rundkurs der Start
        let goal = if next == 0 && self.lap > 0 && !r.desc.closed { r.len - r.start - 0.5 } else { ends[next] };
        let left = r.gap(was, goal);
        if gone <= 0.0 || !(left >= 0.0 && left < gone || (left == 0.0 && gone > 0.0)) {
            return;
        }
        // Dieser Teil des Schritts lag noch davor
        let after = dt * (1.0 - left / gone);
        if self.lap == 0 {
            (self.lap, self.sector, self.time) = (1, 0, after);
            self.sectors.clear();
            return;
        }
        let until = self.time - after;
        let took = until - self.sectors.iter().sum::<f32>();
        self.sectors.push(took);
        let k = self.sectors.len();
        let gap = (self.best_sectors.len() >= k).then(|| until - self.best_sectors[..k].iter().sum::<f32>());
        mark(Mark::Sector(k, took, gap));
        self.sector = next;
        if next == 0 {
            let best = self.best.is_none_or(|b| until < b);
            if best {
                (self.best, self.best_sectors) = (Some(until), self.sectors.clone());
            }
            (self.last, self.time, self.lap) = (Some(until), after, self.lap + 1);
            self.sectors.clear();
            mark(Mark::Lap(until, best));
        }
    }
    /// An eine Stelle gesetzt: von hier weiter, ohne einen Sprung zu zählen
    pub fn moved(&mut self) {
        (self.along, self.back) = (None, 0.0);
    }
}

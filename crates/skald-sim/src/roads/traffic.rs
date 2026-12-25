//! Karren auf den Straßen: Jede Kante ist eine Schlange mit begrenztem Platz. Ist die nächste voll, wartet man, und
//! der Stau reicht in die Straßen davor zurück. Gerechnet wird nur, wenn jemand ein Ende erreicht.
use super::Roads;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Wer länger wartet, drängelt sich hinein: Sonst könnte ein Ring für immer stehen
const PATIENCE: f32 = 60.0;
/// Sekunden zwischen zwei Karren über eine Kreuzung
const GATE: f32 = 1.5;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Traffic {
    /// Wer auf der Kante ist, der vorderste zuerst
    pub lanes: Vec<VecDeque<u32>>,
    /// Wer am Ende einer anderen Kante auf Platz hier wartet
    wait: Vec<VecDeque<u32>>,
    /// Frühester Schritt für den nächsten über die Kreuzung
    open: Vec<u32>,
    /// Gleitendes Mittel der Wartezeit in Sekunden
    pub jam: Vec<f32>,
    /// Durchgefahrene seit dem letzten Zählen, für Karten und Zahlen
    pub passed: Vec<f32>,
    /// Meter je Karren, Sekunden je Schritt
    pub length: f32,
    pub tick: f32,
}
/// Wer wann wieder geweckt werden soll
pub type Wakes = Vec<(u32, u32)>;

impl Traffic {
    pub fn new(length: f32, tick: f32) -> Self {
        Self { length, tick, ..Self::default() }
    }
    pub fn fit(&mut self, r: &Roads) {
        let n = r.segs.len() * 2;
        self.lanes.resize(n, VecDeque::new());
        self.wait.resize(n, VecDeque::new());
        self.open.resize(n, 0);
        self.jam.resize(n, 0.0);
        self.passed.resize(n, 0.0);
    }
    fn room(&self, r: &Roads, edge: u32) -> bool {
        let lanes = r.desc(edge / 2).lanes.max(1) as f32;
        (self.lanes[edge as usize].len() as f32) < (r.len(edge / 2) * lanes / (self.length + 1.0)).max(1.0)
    }
    pub fn enter(&mut self, edge: u32, who: u32) {
        self.lanes[edge as usize].push_back(who);
        self.passed[edge as usize] += 1.0;
    }
    /// Von der Straße nehmen, egal von wo. Weckt den nächsten und wen draußen wartet
    pub fn leave(&mut self, edge: u32, who: u32, now: u32, wake: &mut Wakes) {
        let q = &mut self.lanes[edge as usize];
        let Some(k) = q.iter().position(|w| *w == who) else { return };
        q.remove(k);
        let gate = now + (GATE / self.tick).ceil() as u32;
        if let (0, Some(next)) = (k, q.front()) {
            wake.push((*next, gate));
        }
        if let Some(w) = self.wait[edge as usize].pop_front() {
            wake.push((w, gate));
        }
    }
    /// Darf `who` von `edge` auf `next`? Wenn nicht, wird er geweckt, sobald es weitergeht. `since`: Schritt, in dem
    /// er am Ende war
    pub fn pass(&mut self, r: &Roads, edge: u32, next: u32, who: u32, since: u32, now: u32, wake: &mut Wakes) -> bool {
        if self.lanes[edge as usize].front() != Some(&who) {
            return false;
        }
        let waited = (now - since.min(now)) as f32 * self.tick;
        if now < self.open[edge as usize] {
            wake.push((who, self.open[edge as usize]));
            return false;
        }
        if !self.room(r, next) && waited < PATIENCE {
            let w = &mut self.wait[next as usize];
            if !w.contains(&who) {
                w.push_back(who);
            }
            wake.push((who, since + (PATIENCE / self.tick) as u32 + 1));
            return false;
        }
        self.wait[next as usize].retain(|w| *w != who);
        let lanes = r.desc(edge / 2).lanes.max(1) as f32;
        self.open[edge as usize] = now + (GATE / lanes / self.tick).ceil() as u32;
        let j = &mut self.jam[edge as usize];
        *j += (waited - *j) * 0.1;
        self.leave(edge, who, now, wake);
        self.enter(next, who);
        true
    }
    /// Jemanden von der Straße nehmen, auch wenn er gerade auf Platz auf `next` wartet
    pub fn forget(&mut self, edge: u32, next: Option<u32>, who: u32, now: u32, wake: &mut Wakes) {
        self.leave(edge, who, now, wake);
        if let Some(w) = next.and_then(|n| self.wait.get_mut(n as usize)) {
            w.retain(|x| *x != who);
        }
    }
    pub(crate) fn riders(&self) -> impl Iterator<Item = u32> + '_ {
        self.lanes.iter().chain(&self.wait).flatten().copied()
    }
    /// Alle von den Straßen nehmen
    pub fn clear(&mut self) {
        self.lanes.iter_mut().chain(&mut self.wait).for_each(VecDeque::clear);
    }
    /// Staus vergehen, auch wenn niemand mehr kommt
    pub fn calm(&mut self) {
        self.jam.iter_mut().for_each(|j| *j *= 0.9);
        self.passed.iter_mut().for_each(|p| *p *= 0.9);
    }
    /// Wie weit jeder auf dieser Kante ist: `free` = Meter, die er bei freier Fahrt hätte
    pub fn places(&self, r: &Roads, edge: u32, free: impl Fn(u32) -> f32, mut out: impl FnMut(u32, f32, u32)) {
        let lanes = r.desc(edge / 2).lanes.max(1);
        let mut ahead = vec![f32::MAX; lanes as usize];
        for (k, who) in self.lanes[edge as usize].iter().enumerate() {
            let lane = k as u32 % lanes;
            let a = &mut ahead[lane as usize];
            let s = free(*who).min(*a - self.length - 1.0).max(0.0);
            *a = s;
            out(*who, s, lane);
        }
    }
}

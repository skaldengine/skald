//! Was ein Weg kostet: Flächenarten, Türen, Gefahren, Sprünge.
use crate::{DEEP, DOOR, WATER, tile::JumpKind};
use glam::Vec3;

/// Ort, den man meidet: In der Mitte kostet jeder Meter um `cost` mehr, am Rand nichts
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Danger {
    pub at: Vec3,
    pub radius: f32,
    pub cost: f32,
}
#[derive(Clone, Debug)]
pub struct Filter<'a> {
    /// Kosten je Meter und Flächenart, 0 oder unendlich = kein Durchgang
    pub cost: [f32; DOOR as usize],
    /// Dasselbe für jede Tür
    pub door: f32,
    /// Türen, durch die sie nicht kommt
    pub shut: &'a [bool],
    /// Türen, die es nicht mehr gibt: Auch abgeschlossen halten sie niemanden mehr auf
    pub gone: &'a [bool],
    /// Türen, durch die sie trotzdem kommt, ein Bit für jede. Gesetzt mit `key`
    pub keys: [u64; 3],
    pub danger: &'a [Danger],
    /// Zusätzliche Meter je Art von Sprung, negativ = kann sie nicht
    pub jump: [f32; 5],
}
impl Default for Filter<'_> {
    fn default() -> Self {
        let mut cost = [1.0; DOOR as usize];
        (cost[WATER as usize], cost[DEEP as usize]) = (3.0, 0.0);
        let jump = [2.0, 3.0, 2.5, 4.0, 2.0];
        Self { cost, door: 1.5, shut: &[], gone: &[], keys: [0; 3], danger: &[], jump }
    }
}
impl Filter<'_> {
    /// Sie hat den Schlüssel zu dieser Tür
    pub fn key(&mut self, door: usize) {
        if let Some(b) = self.keys.get_mut(door / 64) {
            *b |= 1 << (door % 64);
        }
    }
    fn has_key(&self, door: usize) -> bool {
        self.keys.get(door / 64).is_some_and(|b| b >> (door % 64) & 1 == 1)
    }
    /// Kosten je Meter, `None`: kein Durchgang
    pub fn per_metre(&self, area: u8) -> Option<f32> {
        let c = match area {
            a if a >= DOOR => {
                let k = (a - DOOR) as usize;
                let is = |all: &[bool]| all.get(k).copied().unwrap_or(false);
                if is(self.shut) && !is(self.gone) && !self.has_key(k) { 0.0 } else { self.door }
            }
            a => self.cost[a as usize],
        };
        (c > 0.0 && c.is_finite()).then_some(c)
    }
    pub(super) fn least(&self) -> f32 {
        self.cost.iter().chain([&self.door]).copied().filter(|c| *c > 0.0).fold(1.0, f32::min)
    }
    /// Nie unter 0 und nie unendlich: Sonst liefe die Suche im Kreis, weil jede Runde den Weg billiger macht
    pub(super) fn fear(&self, p: Vec3) -> f32 {
        let one = |d: &Danger| {
            let near = 1.0 - p.distance(d.at) / d.radius.max(0.01);
            if near > 0.0 && d.cost > 0.0 { d.cost.min(1e4) * near } else { 0.0 }
        };
        self.danger.iter().map(one).sum()
    }
    pub(super) fn hop(&self, k: JumpKind) -> Option<f32> {
        let c = self.jump[k as usize];
        (c >= 0.0).then_some(c)
    }
}

//! Die Karte unter einem Stück: jede Säule einmal. Alle Stücke übereinander teilen sie sich.
use super::{Column, Maker};
use crate::cell::EDGE;
use glam::IVec2;
use std::sync::Arc;

/// So viele Säulen Rand gehören dazu
const PAD: i32 = 2;
const SIDE: i32 = EDGE + PAD * 2;

pub struct Sheet {
    all: Vec<Column>,
    /// Tiefster und höchster Boden
    pub low: i32,
    pub high: i32,
}
impl Sheet {
    pub fn at(&self, x: i32, z: i32) -> &Column {
        &self.all[((z + PAD) * SIDE + x + PAD) as usize]
    }
    /// Tiefster Boden zwei Schritte ringsum
    pub fn low_near(&self, x: i32, z: i32) -> i32 {
        let near = [(-PAD, 0), (PAD, 0), (0, -PAD), (0, PAD), (0, 0)];
        near.into_iter().map(|(i, j)| self.at(x + i, z + j).y).min().unwrap_or(0)
    }
}
impl Maker {
    pub(crate) fn sheet(&self, level: u8, at: IVec2) -> Arc<Sheet> {
        self.keep.sheet(level, at, || {
            let (step, half) = (1 << level, (1 << level) / 2);
            let lo = at * EDGE * step;
            let all: Vec<Column> = (0..SIDE * SIDE)
                .map(|k| lo + (IVec2::new(k % SIDE, k / SIDE) - PAD) * step + half)
                .map(|p| self.survey(p.x as f64, p.y as f64))
                .collect();
            let (low, high) = all.iter().fold((i32::MAX, 0), |(a, b), c| (a.min(c.y), b.max(c.y)));
            Sheet { all, low, high }
        })
    }
}

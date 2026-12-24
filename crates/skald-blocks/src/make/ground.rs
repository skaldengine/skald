//! Wie hoch der Boden steht und zu welcher Gegend er gehört, und woraus die Schichten darunter sind.
use super::{Grid, Maker, Sheet};
use crate::{
    cell::{AIR, EDGE, index},
    noise::{flat, layers, ridges},
};
use glam::{DVec2, IVec3};

/// Eine Stelle der Karte
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Column {
    /// Der oberste Block
    pub y: i32,
    /// Nummer der Gegend
    pub biome: u8,
}
/// Leichter als dieser Anteil zählt eine Gegend nicht mit
const LEAST: f32 = 0.03;
/// So viele Blöcke unter der Decke der Welt endet jeder Berg
const ROOM: i32 = 12;

impl Maker {
    /// Von einer Gegend zur nächsten gehen die Höhen ineinander über, der Boden wechselt an der Grenze
    pub(super) fn survey(&self, x: f64, z: f64) -> Column {
        let (p, wide) = (DVec2::new(x, z), self.desc.region as f64);
        // Ausgefranste Grenzen statt glatter Bögen
        let q = p + DVec2::new(flat(p / 37.0, self.seed ^ 11) as f64, flat(p / 37.0, self.seed ^ 12) as f64) * 7.0;
        let climate = |s: u32| (layers(q / wide, self.seed ^ s, 2) * 0.85 + 0.5).clamp(0.0, 1.0);
        let (warm, moist) = (climate(21), climate(22));
        let share = |b: &crate::desc::BiomeDesc| {
            let d = (warm - b.warm) * (warm - b.warm) + (moist - b.moist) * (moist - b.moist);
            let w = 1.0 / (d + 0.002);
            w * w * w
        };
        let shares: Vec<f32> = self.desc.biome.iter().map(share).collect();
        let sum: f32 = shares.iter().sum();
        let (mut y, mut all, mut best) = (0.0, 0.0, 0);
        for (k, (b, w)) in self.desc.biome.iter().zip(&shares).enumerate() {
            if *w > shares[best] {
                best = k;
            }
            if *w < sum * LEAST {
                continue;
            }
            let s = p / b.wide as f64;
            let mut h = b.base + b.hills * layers(s, self.seed ^ 31, 4);
            if b.peaks > 0.0 {
                h += b.peaks * ridges(s * 0.5, self.seed ^ 41, 4);
            }
            y += h * w;
            all += w;
        }
        let y = (y / all.max(1e-12)).round() as i32;
        Column { y: y.clamp(1, self.desc.height - ROOM), biome: best as u8 }
    }
    /// Fels, Boden, Wasser und Höhlen
    pub(super) fn lay(&self, g: &mut Grid, land: &Sheet) {
        let (s, sea) = (g.step, self.desc.sea);
        let caves = (g.key.level == 0).then(|| self.caves.open(g.lo)).flatten();
        for z in 0..EDGE {
            for x in 0..EDGE {
                let c = land.at(x, z);
                let soil = &self.soils[c.biome as usize];
                let wet = c.y < sea + 1;
                let (top, under) = if wet { (soil.shore, soil.shore) } else { (soil.top, soil.under) };
                let top = if g.key.level >= super::BARE && !wet { soil.far } else { top };
                let deep = self.desc.biome[c.biome as usize].deep;
                for k in 0..EDGE {
                    let at = IVec3::new(x, k, z);
                    // Eine grobe Zelle gilt als voll, wenn ihre Mitte im Boden liegt
                    let y = g.lo.y + k * s + s / 2;
                    let cell = if y > c.y {
                        if y < sea { self.water } else { AIR }
                    } else if g.lo.y + k * s <= 0 {
                        self.bed
                    } else if caves.as_ref().is_some_and(|o| self.may_open(y, land.low_near(x, z), c) && o.at(at)) {
                        AIR
                    } else if y + s > c.y {
                        top
                    } else if c.y - y < deep.max(1) {
                        under
                    } else {
                        self.rock
                    };
                    g.cells[index(at)] = cell;
                }
            }
        }
    }
    /// Darf hier eine Höhle sein? Unter dem Wasser und an seinem Ufer bleibt der Grund dicht, sonst stünde es als Wand
    /// in der Luft. `low`: tiefster Boden ringsum
    pub(super) fn may_open(&self, y: i32, low: i32, c: &Column) -> bool {
        y > 1 && y <= c.y - self.desc.cave.cover && (low >= self.desc.sea || y < low - 3)
    }
    /// Gähnt an dieser Stelle eine Höhle? Für einzelne Stellen, etwa unter einem Baum
    pub(super) fn is_open(&self, p: IVec3, c: &Column) -> bool {
        if !self.caves.any() {
            return false;
        }
        let near = [(-2, 0), (2, 0), (0, -2), (0, 2)].map(|(x, z)| self.column(p.x + x, p.z + z).y);
        let low = near.into_iter().fold(c.y, i32::min);
        self.may_open(p.y, low, c) && self.caves.is_open(p)
    }
}

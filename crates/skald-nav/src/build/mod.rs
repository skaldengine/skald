//! Eine Kachel des Netzes bauen: Festes in Säulen zerlegen, begehbare Zellen finden, vom Rand abrücken, zu Flächen
//! verbinden, Umrisse glätten, in Vielecke teilen.
mod contour;
mod floor;
mod jumps;
mod merge;
mod outline;
mod region;
mod triangles;
mod voxel;

#[cfg(test)]
mod tests;

use crate::{Body, Raster, Tile};
use glam::{Vec2, Vec3};

/// Dreiecke eines festen Körpers. Außen ist, von wo aus sie gegen den Uhrzeigersinn laufen.
pub struct Shape {
    pub tris: Vec<[Vec3; 3]>,
}
/// Bereich mit eigener Flächenart: ein Vieleck in der Ebene zwischen zwei Höhen
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub area: u8,
    pub ring: Vec<Vec2>,
    pub low: f32,
    pub high: f32,
}
impl Mark {
    pub fn holds(&self, p: Vec3) -> bool {
        if p.y < self.low || p.y > self.high {
            return false;
        }
        let mut inside = false;
        for (i, a) in self.ring.iter().enumerate() {
            let b = self.ring[(i + 1) % self.ring.len()];
            if (a.y > p.z) != (b.y > p.z) && p.x < (b.x - a.x) * (p.z - a.y) / (b.y - a.y) + a.x {
                inside = !inside;
            }
        }
        inside
    }
}
/// Was es an einem Ort gibt
pub struct Site<'a> {
    pub shapes: &'a [Shape],
    /// Höhe des Geländes und y seiner Normale
    pub land: &'a dyn Fn(f32, f32) -> Option<(f32, f32)>,
    /// Ist an dieser Stelle unter dem Gelände Luft? Für Höhlen
    pub hollow: &'a dyn Fn(Vec3) -> bool,
    /// Wasserspiegel
    pub water: &'a dyn Fn(f32, f32) -> Option<f32>,
    pub marks: &'a [Mark],
}
/// Ausschnitt mit Rand, in dem gerechnet wird
#[derive(Clone, Copy)]
struct Frame {
    x: f32,
    z: f32,
    cell: f32,
    /// Zellen je Kante samt Rand
    w: usize,
    /// Breite des Rands in Zellen
    rim: usize,
}
impl Frame {
    fn center(&self, i: usize, j: usize) -> Vec3 {
        Vec3::new(self.x + (i as f32 + 0.5) * self.cell, 0.0, self.z + (j as f32 + 0.5) * self.cell)
    }
}
/// So weit reichen Dinge außerhalb der Kachel in sie hinein, in Metern
pub fn rim(b: &Body, r: &Raster) -> f32 {
    let reach = if b.drop > 0.0 || b.leap > 0.0 || b.climb > 0.0 { b.leap.max(1.2) + 2.0 * b.radius } else { 0.0 };
    ((b.radius.max(reach) / r.cell).ceil() + 2.0) * r.cell
}
pub fn build(site: &Site, b: &Body, r: &Raster, (tx, tz): (i32, i32)) -> Tile {
    let rim = (rim(b, r) / r.cell).round() as usize;
    let edge = rim as f32 * r.cell;
    let f = Frame {
        x: tx as f32 * r.size() - edge,
        z: tz as f32 * r.size() - edge,
        cell: r.cell,
        w: r.cells + 2 * rim,
        rim,
    };
    let cols = voxel::columns(site, &f);
    let mut floor = floor::Floor::new(&cols, b, &f);
    floor.shrink(b.radius / r.cell);
    floor.paint(site, b, &f);
    let regions = region::split(&mut floor, &f);
    let mut t = outline::tile(&floor, regions, b, &f, r);
    if b.drop > 0.0 || b.leap > 0.0 || b.climb > 0.0 {
        jumps::find(&mut t, &cols, &floor, b, &f);
    }
    t
}

//! Der Grund eines Beckens, abgetastet am Gelände und an allen festen Körpern. Je Zelle zählt der unterste freie Raum:
//! sein Boden und was darüber hängt. So wird aus einem gehobenen Tor von selbst ein Spalt, durch den es schießt.
use super::grid::{Grid, WALL};
use crate::{assets::Height, phys::Phys};
use glam::Vec2;
use rayon::prelude::*;

/// Niedrigere Hohlräume zählen als voll
const SLIT: f32 = 0.04;

/// Womit abgetastet wird
pub struct Probe<'a> {
    pub phys: &'a Phys,
    pub height: Option<&'a Height>,
    pub bottom: f32,
    pub top: f32,
}
impl Probe<'_> {
    /// Boden und Decke an einer Stelle
    fn look(&self, p: Vec2) -> (f32, f32) {
        let ground = self.height.map_or(if self.bottom < 0.0 { 0.0 } else { self.bottom }, |h| h.at(p.x, p.y));
        let mut solid = self.phys.column(p, self.bottom, self.top);
        solid.push((f32::MIN, ground.max(self.bottom)));
        solid.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut floor = f32::MIN;
        for (lo, hi) in solid {
            if lo > floor + SLIT && floor > f32::MIN {
                return (floor, lo);
            }
            floor = floor.max(hi);
        }
        if floor >= self.top - SLIT { (WALL, f32::MAX) } else { (floor, f32::MAX) }
    }
    /// Alle Zellen dieser Zeilen abtasten
    pub fn rows(&self, g: &mut Grid, from: usize, to: usize) {
        let (nx, cell, corner) = (g.nx, g.cell, g.corner);
        let part = from * nx..to * nx;
        let rows = g.bed[part.clone()].par_chunks_mut(nx).zip(g.lid[part].par_chunks_mut(nx)).enumerate();
        rows.for_each(|(j, (bed, lid))| {
            for i in 0..nx {
                let p = corner + Vec2::new(i as f32 + 0.5, (from + j) as f32 + 0.5) * cell;
                (bed[i], lid[i]) = self.look(p);
            }
        });
    }
    /// Zellen im Rechteck neu abtasten. Wasser, das keinen Platz mehr hat, weicht in die Nachbarzellen aus.
    pub fn patch(&self, g: &mut Grid, lo: Vec2, hi: Vec2) -> bool {
        let mut changed = false;
        for (i, j) in g.cells(lo - g.cell, hi + g.cell) {
            let k = j * g.nx + i;
            let (bed, lid) = self.look(g.at(i, j));
            if (bed, lid) == (g.bed[k], g.lid[k]) {
                continue;
            }
            changed = true;
            let (old, h) = (g.bed[k], g.h[k]);
            (g.bed[k], g.lid[k]) = (bed, lid);
            let rest = (old + h - bed).max(0.0).min(h);
            if h > rest {
                g.h[k] = rest;
                self.spill(g, i, j, h - rest);
            }
        }
        changed
    }
    fn spill(&self, g: &mut Grid, i: usize, j: usize, h: f32) {
        let reach = 2;
        let near = |v: usize, n: usize| v.saturating_sub(reach).max(1)..(v + reach + 1).min(n - 1);
        let mut to = vec![];
        for b in near(j, g.nz) {
            to.extend(near(i, g.nx).map(|a| b * g.nx + a).filter(|k| g.bed[*k] < WALL && g.h[*k] > 0.01));
        }
        let part = h / to.len().max(1) as f32;
        to.iter().for_each(|k| g.h[*k] += part);
    }
}

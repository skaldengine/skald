//! Eine Fabrik im Bild. Was steht, wird nur neu zusammengestellt, wenn jemand baut oder die Kamera weiterzieht: Nahe
//! Teile sind Dinge mit Schatten, ferne stehen in der Menge der Karte. Was sich bewegt, steht in `moving.rs`.
mod bits;
mod moving;
mod pick;
mod soil;
mod tone;

pub(super) use soil::Veins;
pub(super) use tone::SHOWS;

use super::{
    Living, code,
    crowd::STEP,
    draw::{GRAIN, SHADE, luck},
};
use crate::world::World;
use bits::Bit;
use glam::Vec3;
use skald_render::{Dress, Gait, Instance, Walker};
use skald_sim::{Sim, factory::col::*};
use skald_work::gather;
use std::collections::HashMap;

/// So weit sind Teile von einem Feld einzelne Dinge
const NEAR: f32 = 45.0;
/// So weit ist es jede Ware auf einem Band, und so weit ohne die Menge der Karte
const ITEMS: f32 = 16.0;
const ITEMS_ALONE: f32 = 90.0;
/// Dahinter sieht niemand mehr eine Ware
const GONE: f32 = 220.0;

/// Modell, Biegung, Arm und Leitung eines Teils als Nummern in [`Plant::models`]
type Looks = [Option<u16>; 4];

#[derive(Default)]
pub(super) struct Plant {
    models: Vec<String>,
    parts: Vec<Looks>,
    goods: Vec<Option<u16>>,
    /// Wofür der Rest gilt: Stand der Fabrik, Übersicht, erste Pose in der Menge
    key: Option<(u32, u32, Option<usize>)>,
    eyes: Vec<Vec3>,
    marked: Vec<u64>,
    /// Zählt hoch, wenn neu zusammengestellt wurde
    pub version: u32,
    near: Vec<Bit>,
    far: Vec<Walker>,
    /// Bänder, auf denen jede Ware ein Ding ist, und Greifer, deren Arm eines ist
    belts: Vec<bool>,
    arms: Vec<bool>,
    /// Zu jedem Modell das nächste, das steht: Ort und Drehung
    closest: Vec<(u16, Vec3, f32)>,
}
impl Plant {
    pub fn new(s: &Sim) -> Self {
        let Some(f) = &s.factory else { return Self::default() };
        let parts = f.list.parts.iter().flat_map(|p| p.desc.models());
        let mut models: Vec<String> = parts.chain(s.desc.goods.values().map(|g| &g.model)).cloned().collect();
        models.retain(|m| !m.is_empty());
        models.sort_unstable();
        models.dedup();
        let find = |n: &String| models.binary_search(n).ok().map(|k| k as u16);
        let looks = f.list.parts.iter().map(|p| p.desc.models().map(find)).collect();
        // Waren stehen in der Fabrik in derselben Reihenfolge wie in der Datei
        let goods = s.desc.goods.values().map(|g| find(&g.model)).collect();
        Self { parts: looks, goods, models, ..Self::default() }
    }
    /// Für jedes Modell eine Haltung in der Menge. Zurück kommt die Nummer der ersten
    pub fn poses(&self, gaits: &mut Vec<Gait>, models: &mut Vec<Dress>) -> usize {
        let first = gaits.len();
        for m in &self.models {
            gaits.push(Gait { first: models.len() as u32, count: 1, rate: 0.0, pad: 0 });
            models.push(Dress { model: m.clone(), paint: None });
        }
        first
    }
    /// Alles, was steht und fern ist
    pub fn far(&self) -> &[Walker] {
        &self.far
    }
    pub fn closest(&self) -> impl Iterator<Item = (&str, Vec3, f32)> {
        self.closest.iter().map(|(m, p, yaw)| (&self.models[*m as usize][..], *p, *yaw))
    }
}
impl Living {
    /// Nach dem Schritt der Simulation. `gait`: erste Pose dieser Fabrik in der Menge, ohne Menge ist alles ein Ding
    pub(super) fn fit_plant(&mut self, w: &World, gait: Option<usize>) {
        let Some(f) = &self.sim.factory else { return };
        let eyes: Vec<Vec3> = w.cameras().map(|c| c.pos).collect();
        // Farben einer Übersicht ändern sich, auch wenn niemand baut
        let tone = self.show.as_ref().map_or(0, |_| 1 + (w.time * 2.0) as u32);
        let (p, key) = (&self.plant, Some((f.changed, tone, gait)));
        let still = p.eyes.len() == eyes.len() && p.eyes.iter().zip(&eyes).all(|(a, b)| a.distance(*b) < STEP);
        if still && p.key == key && p.marked == self.marked {
            return;
        }
        let mut p = std::mem::take(&mut self.plant);
        p.sort_out(self, w, gait);
        (p.key, p.eyes, p.marked) = (key, eyes, self.marked.clone());
        p.version = p.version.wrapping_add(1);
        self.plant = p;
    }
    /// Alles aus dieser Fabrik, was einzeln gezeichnet wird
    pub(super) fn plant_instances(&self, w: &World, mesh: &HashMap<String, u32>, part: f32, out: &mut Vec<Instance>) {
        let Some(f) = &self.sim.factory else { return };
        let p = &self.plant;
        let ids: Vec<Option<u32>> = p.models.iter().map(|m| mesh.get(m).copied()).collect();
        let tables = &self.sim.stage.tables;
        let one = |k: usize| {
            let b = &p.near[k];
            let (table, r) = (b.table as usize, b.row as usize);
            let t = &tables[table];
            if !t.is_live(r) {
                return None;
            }
            let mut i = Instance::new(ids[b.model as usize]?, b.at);
            i.variation = Self::shade(luck(r));
            i.rt = b.shade;
            if table == MACHINES {
                // Was leuchtet, leuchtet nur, wenn sie arbeitet
                i.glow = (t.u(STATE)[r] == WORKS) as u32 as f32;
            }
            self.accent(&mut i, table, r);
            Some(i)
        };
        out.append(&mut gather(p.near.len(), GRAIN, |r, out| out.extend(r.filter_map(one))));
        self.moving(w, f, &ids, part, out);
        self.plant_ghosts(w, f, &ids, out);
    }
    /// Hervorgehoben oder in der Farbe der Übersicht, die gerade offen ist
    fn accent(&self, i: &mut Instance, table: usize, r: usize) {
        if self.is_marked(code(table, self.sim.stage.tables[table].id(r))) {
            (i.glow, i.tint) = (1.6, [1.0, 0.85, 0.5, 0.35]);
        }
        if let Some(c) = self.part_tone(table, r) {
            i.tint = [c[0], c[1], c[2], 0.75];
        }
    }
}

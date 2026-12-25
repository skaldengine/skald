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

const NEAR: f32 = 45.0;
const ITEMS: f32 = 16.0;
const ITEMS_ALONE: f32 = 90.0;
const GONE: f32 = 220.0;

type Looks = [Option<u16>; 4];

#[derive(Default)]
pub(super) struct Plant {
    models: Vec<String>,
    parts: Vec<Looks>,
    goods: Vec<Option<u16>>,
    key: Option<(u32, u32, Option<usize>)>,
    eyes: Vec<Vec3>,
    marked: Vec<u64>,
    pub version: u32,
    near: Vec<Bit>,
    far: Vec<Walker>,
    belts: Vec<bool>,
    arms: Vec<bool>,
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
        let goods = s.desc.goods.values().map(|g| find(&g.model)).collect();
        Self { parts: looks, goods, models, ..Self::default() }
    }
    pub fn poses(&self, gaits: &mut Vec<Gait>, models: &mut Vec<Dress>) -> usize {
        let first = gaits.len();
        for m in &self.models {
            gaits.push(Gait { first: models.len() as u32, count: 1, rate: 0.0, pad: 0 });
            models.push(Dress { model: m.clone(), paint: None });
        }
        first
    }
    pub fn far(&self) -> &[Walker] {
        &self.far
    }
    pub fn closest(&self) -> impl Iterator<Item = (&str, Vec3, f32)> {
        self.closest.iter().map(|(m, p, yaw)| (&self.models[*m as usize][..], *p, *yaw))
    }
}
impl Living {
    pub(super) fn fit_plant(&mut self, w: &World, gait: Option<usize>) {
        let Some(f) = &self.sim.factory else { return };
        let eyes: Vec<Vec3> = w.cameras().map(|c| c.pos).collect();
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
                i.glow = (t.u(STATE)[r] == WORKS) as u32 as f32;
            }
            self.accent(&mut i, table, r);
            Some(i)
        };
        out.append(&mut gather(p.near.len(), GRAIN, |r, out| out.extend(r.filter_map(one))));
        self.moving(w, f, &ids, part, out);
        self.plant_ghosts(w, f, &ids, out);
    }
    fn accent(&self, i: &mut Instance, table: usize, r: usize) {
        if self.is_marked(code(table, self.sim.stage.tables[table].id(r))) {
            (i.glow, i.tint) = (1.6, [1.0, 0.85, 0.5, 0.35]);
        }
        if let Some(c) = self.part_tone(table, r) {
            i.tint = [c[0], c[1], c[2], 0.75];
        }
    }
}

mod sowing;
#[cfg(test)]
mod tests;

use super::{Flora, Kind};
use crate::{
    land::Land,
    noise::{next, smooth},
};
use glam::{Vec2, Vec3};
use sowing::Sowing;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plant {
    pub id: u64,
    pub kind: u16,
    pub model: u16,
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub girth: f32,
    pub hue: f32,
    pub lean: Vec2,
}
impl Plant {
    pub fn size(&self) -> Vec3 {
        Vec3::new(self.girth, 1.0, self.girth) * self.scale
    }
}
#[derive(Clone, Copy)]
struct Spot {
    p: Vec2,
    dice: u32,
    rank: u32,
    scale: f32,
    den: Option<f32>,
}
const HALF: i32 = 1 << 26;
const LOOKS: u32 = 0x5BD1_E995;

fn third(dice: u32) -> f32 {
    let mut h = dice ^ LOOKS;
    (next(&mut h), next(&mut h), next(&mut h)).2
}

pub fn id(kind: usize, i: i32, j: i32) -> u64 {
    (kind as u64) << 56 | ((i + HALF) as u64 & 0x0FFF_FFFF) << 28 | ((j + HALF) as u64 & 0x0FFF_FFFF)
}

impl Flora {
    pub fn plants(&self, land: &Land, lo: Vec2, hi: Vec2, far: f32, cut: &HashSet<u64>) -> Vec<Plant> {
        self.some(land, lo, hi, &|k| k.desc.far >= far, cut)
    }
    pub fn some(
        &self,
        land: &Land,
        lo: Vec2,
        hi: Vec2,
        which: &dyn Fn(&Kind) -> bool,
        cut: &HashSet<u64>,
    ) -> Vec<Plant> {
        let all: Vec<usize> = (0..self.kinds.len()).filter(|k| which(&self.kinds[*k])).collect();
        let (mut out, mut sowing) = (vec![], Sowing::new(self, land, &all, (lo, hi)));
        for (k, kind) in all.into_iter().map(|k| (k, &self.kinds[k])) {
            for s in sowing.spots(k, (lo, hi)) {
                let c = (s.p / kind.desc.spacing).floor();
                let id = id(k, c.x as i32, c.y as i32);
                if !cut.contains(&id) {
                    out.push(self.grow(land, k, &s, id));
                }
            }
        }
        out
    }
    pub fn plant(&self, land: &Land, id: u64) -> Option<Plant> {
        let k = (id >> 56) as usize;
        let step = self.kinds.get(k)?.desc.spacing;
        let c = |v: u64| (v & 0x0FFF_FFFF) as i32 - HALF;
        let lo = Vec2::new(c(id >> 28) as f32, c(id) as f32) * step;
        let own = |o: &Kind| std::ptr::eq(o, &self.kinds[k]);
        self.some(land, lo - 0.01, lo + step + 0.01, &own, &HashSet::new()).into_iter().find(|p| p.id == id)
    }
    fn grow(&self, land: &Land, k: usize, s: &Spot, id: u64) -> Plant {
        let d = &self.kinds[k].desc;
        let mut h = s.dice ^ LOOKS;
        let mut dice = || next(&mut h);
        let model = (dice() * d.models.len() as f32) as usize;
        let yaw = dice() * 360.0;
        dice();
        let scale = s.scale;
        let g = if s.den.is_some() { Vec2::ZERO } else { land.setting().slope(s.p) * d.align };
        let tilt = Vec2::from_angle(dice() * std::f32::consts::TAU) * (d.tilt.to_radians().sin() * dice());
        let lean = (-g / (1.0 + g.length_squared()).sqrt() + tilt).clamp_length_max(0.95);
        let free = if d.far >= super::TREE { 1.0 - smooth(0.25, 0.7, land.canopy(s.p)) } else { 0.0 };
        let girth = (d.girth[0] + (d.girth[1] - d.girth[0]) * dice()) * (1.0 + d.spread * free);
        let hue = dice() * 0.5 + self.kinds[k].grove(s.p, 0xC01) * 0.5;
        let y = s.den.unwrap_or_else(|| land.height(s.p, land.desc.cell, crate::Use::Walk)) - d.sink * scale;
        Plant {
            id,
            kind: k as u16,
            model: model.min(d.models.len() - 1) as u16,
            pos: Vec3::new(s.p.x, y, s.p.y),
            yaw,
            scale,
            girth: girth.max(0.05),
            hue,
            lean,
        }
    }
}

use super::pieces::{Piece, Reach, SIDE};
use crate::{
    WaterDesc, WaterSet,
    water::{COLS, DRY, Fall},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable, cast_slice};
use glam::Vec3;
use skald_gpu::{Buffer, Gpu, Image, ImageDesc, Loader, vk};
use std::sync::Arc;

const EVERY: usize = (COLS - 1) / SIDE as usize;
const REACH: usize = 80;
const FALLS: f32 = 0.2;
const SAME: f32 = 0.6;
const SOFT: f32 = 0.9;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Bank {
    pub pos: [f32; 3],
    steep: f32,
    flow: [f32; 2],
    uv: [f32; 2],
    normal: [f32; 3],
    turb: f32,
    pub rim: f32,
    pad: [f32; 3],
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Pool {
    color: [f32; 3],
    murk: f32,
    absorb: [f32; 3],
    waves: f32,
    foam: f32,
    speed: f32,
    level: f32,
    bound: f32,
}
impl Pool {
    pub fn of(d: &WaterDesc, lift: f32) -> Self {
        let g = d.gpu(0, 0);
        Self {
            color: g.color,
            murk: g.murk,
            absorb: g.absorb,
            waves: g.waves,
            foam: g.foam,
            speed: g.speed,
            level: d.pos.y + lift,
            bound: g.bound,
        }
    }
}

pub struct Bed {
    pub set: Arc<WaterSet>,
    pub banks: Buffer,
    pub reaches: Vec<Reach>,
    pub falls: Vec<Fall>,
    pub map: Image,
}
impl Bed {
    pub fn new(gpu: &Arc<Gpu>, set: &Arc<WaterSet>) -> Result<Self> {
        let (mut banks, mut reaches) = (vec![], vec![]);
        for (k, d) in set.list.iter().enumerate() {
            let new = banks_of(d, &set.list);
            reaches.extend(reaches_of(&new, banks.len() as u32, k as u32));
            banks.extend(new);
        }
        if banks.is_empty() {
            banks.push(Bank::zeroed());
        }
        let level: Vec<f32> = set.map.iter().map(|v| v.y).collect();
        let level = if level.is_empty() { vec![DRY] } else { level };
        let n = set.n.max(1) as u32;
        let mut l = Loader::new(gpu)?;
        Ok(Self {
            set: set.clone(),
            banks: l.buffer("river banks", cast_slice(&banks))?,
            reaches,
            falls: set.list.iter().flat_map(|w| w.falls()).collect(),
            map: l.image(&ImageDesc::d2("water level", vk::Format::R32_SFLOAT, n, n), cast_slice(&level), &[0])?,
        })
    }
    pub fn area(&self) -> [f32; 4] {
        [self.set.corner.x, self.set.corner.y, 1.0 / (self.set.step * self.set.n as f32), 0.45]
    }
}

fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn on_a_lake(lakes: &[WaterDesc], p: Vec3) -> f32 {
    let one = |l: &WaterDesc| {
        let d = (p - l.pos).abs();
        let side = (l.size[0] * 0.5 - d.x).min(l.size[1] * 0.5 - d.z);
        soft(side) * soft((SAME - d.y) / SAME * 2.0)
    };
    lakes.iter().filter(|l| l.path.is_empty()).map(one).fold(0.0, f32::max)
}
pub fn banks_of(d: &WaterDesc, all_water: &[WaterDesc]) -> Vec<Bank> {
    let all = d.rows();
    let rows = all.len();
    let at = |r: usize, c: usize| Vec3::from(all[r].vert(c).pos);
    let ends = [0, rows.saturating_sub(1)];
    let ends: Vec<Vec3> = ends.into_iter().filter(|r| *r < rows).map(|r| at(r, COLS / 2)).collect();
    let one = |r: usize, c: usize| {
        let v = all[r].vert(c);
        let across = at(r, (c + 1).min(COLS - 1)) - at(r, c.saturating_sub(1));
        let along = at((r + 1).min(rows - 1), c) - at(r.saturating_sub(1), c);
        let n = across.cross(along).normalize_or(Vec3::Y);
        let normal = if n.y < 0.0 { -n } else { n };
        let half = v.half.max(0.1);
        let side = half * (1.0 - (c as f32 / (COLS - 1) as f32 * 2.0 - 1.0).abs());
        let middle = at(r, COLS / 2);
        let end = ends.iter().fold(f32::MAX, |m, e| m.min(middle.distance(*e)));
        let lake = on_a_lake(all_water, v.pos.into());
        let open = lake.max(soft(v.drop));
        let rim = soft(side / SOFT.min(half)).min(1.0 - lake * (1.0 - soft(end / (2.0 * SOFT))));
        let rim = 1.0 - open * (1.0 - rim);
        let (normal, pad) = (normal.into(), [0.0; 3]);
        Bank { pos: v.pos, steep: v.steep, flow: v.flow, uv: v.uv, normal, turb: v.turb, rim, pad }
    };
    (0..rows).flat_map(|r| (0..COLS).step_by(EVERY).map(move |c| (r, c))).map(|(r, c)| one(r, c)).collect()
}
pub fn reaches_of(banks: &[Bank], first: u32, pool: u32) -> Vec<Reach> {
    let wide = SIDE as usize + 1;
    let last = (banks.len() / wide).saturating_sub(1);
    let one = |from: usize| {
        let to = (from + REACH).min(last);
        let part = &banks[from * wide..(to + 1) * wide];
        let start = (Vec3::MAX, Vec3::MIN);
        let grow = |(lo, hi): (Vec3, Vec3), b: &Bank| (lo.min(b.pos.into()), hi.max(b.pos.into()));
        let (lo, hi) = part.iter().fold(start, grow);
        let falls = part.iter().any(|b| b.steep > FALLS);
        Reach { pool, first: first + (from * wide) as u32, rows: (to - from) as u32, lo, hi, falls }
    };
    (0..last).step_by(REACH).map(one).collect()
}
pub fn lake(d: &WaterDesc, level: f32, pool: u32) -> (Piece, [Vec3; 2]) {
    let half = Vec3::new(d.size[0], 0.0, d.size[1]) * 0.5;
    let mid = d.pos.with_y(level);
    let (lo, hi) = (mid - half, mid + half);
    (Piece { at: [lo.x, lo.z], size: d.size, pool, first: 0, rows: 0, last: 0 }, [lo, hi])
}

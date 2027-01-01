use crate::smooth;
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Surface {
    pub grip: f32,
    pub loose: f32,
    pub drag: f32,
    pub rough: f32,
    pub wave: f32,
    pub dust: f32,
    pub color: [f32; 3],
    pub mark: f32,
    pub slick: f32,
    pub shake: Option<[f32; 2]>,
}
impl Default for Surface {
    fn default() -> Self {
        Self {
            grip: 1.0,
            loose: 0.0,
            drag: 0.0,
            rough: 0.0012,
            wave: 1.3,
            dust: 0.0,
            color: [0.3, 0.28, 0.25],
            mark: 1.0,
            slick: 0.0,
            shake: None,
        }
    }
}
impl Surface {
    pub fn shakes(&self) -> [f32; 2] {
        let [much, gap] = self.shake.unwrap_or([0.3 * smooth(0.002, 0.018, self.rough), self.wave]);
        [much.clamp(0.0, 1.0), gap.max(0.05)]
    }
}

#[derive(Clone, Debug)]
pub struct Surfaces {
    names: Vec<String>,
    all: Vec<Surface>,
}
const TEXT: &str = include_str!("../presets/surfaces.toml");

impl Default for Surfaces {
    fn default() -> Self {
        Self::parse("").expect("built-in surfaces")
    }
}
impl Surfaces {
    pub fn parse(own: &str) -> Result<Self> {
        let mut all: toml::Table = TEXT.parse()?;
        crate::desc::merge(&mut all, own.parse().context("surfaces.toml")?);
        let all: BTreeMap<String, Surface> = toml::Value::Table(all).try_into().context("surfaces.toml")?;
        ensure!(all.len() < 256, "surfaces.toml: at most 255 surfaces");
        let (mut names, mut list) = (vec![], vec![]);
        for first in [true, false] {
            for (n, s) in all.iter().filter(|s| (s.0 == "asphalt") == first) {
                names.push(n.clone());
                list.push(s.clone());
            }
        }
        Ok(Self { names, all: list })
    }
    pub fn find(&self, name: &str) -> Option<u8> {
        self.names.iter().position(|n| n == name).map(|i| i as u8)
    }
    pub fn need(&self, name: &str) -> Result<u8> {
        self.find(name).with_context(|| format!("surface '{name}' does not exist. Allowed: {}", self.names.join(", ")))
    }
    pub fn get(&self, i: u8) -> &Surface {
        self.all.get(i as usize).unwrap_or(&self.all[0])
    }
    pub fn name(&self, i: u8) -> &str {
        self.names.get(i as usize).map_or("asphalt", |n| n)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub dist: f32,
    pub normal: Vec3,
    pub surface: u8,
    pub grip: f32,
    pub wet: f32,
    pub even: bool,
    pub who: u32,
    pub vel: Vec3,
}
pub trait Ground {
    fn cast(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot>;
}
pub struct Flat {
    pub surface: u8,
    pub wet: f32,
}
impl Ground for Flat {
    fn cast(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot> {
        let dist = -from.y / dir.y;
        (dir.y < 0.0 && (0.0..max).contains(&dist)).then_some(Spot {
            dist,
            normal: Vec3::Y,
            surface: self.surface,
            grip: 1.0,
            wet: self.wet,
            even: true,
            who: 0,
            vel: Vec3::ZERO,
        })
    }
}

pub fn bumps(x: f32, z: f32) -> f32 {
    let dice = |i: i32, j: i32| {
        let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ (j as u32).wrapping_mul(0x85EB_CA77);
        h = (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ h >> 12).wrapping_mul(0x297A_2D39);
        ((h ^ h >> 15) & 0xffff) as f32 / 32767.5 - 1.0
    };
    let layer = |x: f32, z: f32| {
        let (i, j) = (x.floor(), z.floor());
        let s = |t: f32| t * t * (3.0 - 2.0 * t);
        let (u, v) = (s(x - i), s(z - j));
        let (i, j) = (i as i32, j as i32);
        let (a, b) = (dice(i, j) * (1.0 - u) + dice(i + 1, j) * u, dice(i, j + 1) * (1.0 - u) + dice(i + 1, j + 1) * u);
        a * (1.0 - v) + b * v
    };
    layer(x, z) * 0.68 + layer(x * 2.7 + 31.0, z * 2.7 - 7.0) * 0.32
}

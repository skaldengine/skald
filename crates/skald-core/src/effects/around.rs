use super::Shape;
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct PushDesc {
    pub at: Vec3,
    pub radius: f32,
    pub power: f32,
    pub life: f32,
    pub delay: f32,
}
impl Default for PushDesc {
    fn default() -> Self {
        Self { at: Vec3::ZERO, radius: 6.0, power: 12.0, life: 0.5, delay: 0.0 }
    }
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct VolumeDesc {
    pub file: String,
    pub at: Vec3,
    pub height: f32,
    pub seconds: f32,
    pub loops: bool,
    pub delay: f32,
    pub heat: f32,
    pub density: f32,
    pub wind: f32,
    pub color: [f32; 3],
    pub tint: [f32; 3],
}
impl Default for VolumeDesc {
    fn default() -> Self {
        Self {
            file: String::new(),
            at: Vec3::ZERO,
            height: 3.0,
            seconds: 2.0,
            loops: false,
            delay: 0.0,
            heat: 1.0,
            density: 1.0,
            wind: 1.0,
            color: [0.2, 0.19, 0.18],
            tint: [1.0; 3],
        }
    }
}
impl VolumeDesc {
    pub fn part(&self, age: f32) -> Option<f32> {
        let t = (age - self.delay) / self.seconds;
        if self.loops { (t >= 0.0).then(|| t.fract()) } else { (0.0..1.0).contains(&t).then_some(t) }
    }
}

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct FlowDesc {
    pub at: Vec3,
    pub area: Vec3,
    pub shape: Shape,
    pub size: f32,
    pub below: f32,
    pub heat: f32,
    pub fuel: f32,
    pub smoke: f32,
    pub soot: f32,
    pub vel: Vec3,
    pub ragged: f32,
    pub delay: f32,
    pub seconds: f32,
    pub flame: f32,
    pub linger: f32,
    pub rise: f32,
    pub swirl: f32,
    pub swell: f32,
    pub density: f32,
    pub color: [f32; 3],
    pub tint: [f32; 3],
    pub range: f32,
}
impl Default for FlowDesc {
    fn default() -> Self {
        Self {
            at: Vec3::ZERO,
            area: Vec3::splat(0.3),
            shape: Shape::Box,
            size: 4.0,
            below: 0.25,
            heat: 1.0,
            fuel: 1.5,
            smoke: 0.3,
            soot: 0.5,
            vel: Vec3::new(0.0, 0.8, 0.0),
            ragged: 0.7,
            delay: 0.0,
            seconds: 0.0,
            flame: 0.6,
            linger: 9.0,
            rise: 1.0,
            swirl: 1.0,
            swell: 0.0,
            density: 1.0,
            color: [0.12, 0.115, 0.11],
            tint: [1.0; 3],
            range: 0.0,
        }
    }
}
impl FlowDesc {
    pub fn reach(&self) -> f32 {
        if self.range > 0.0 { self.range } else { self.size * 8.0 }
    }
    pub(super) fn check(&self) -> Result<()> {
        ensure!((0.5..=40.0).contains(&self.size), "size is the width of the box in metres, from 0.5 to 40");
        ensure!(self.shape != Shape::Ring, "shape can be box, ball or surface");
        ensure!(self.area.min_element() > 0.0, "area needs three numbers above 0, half the edges of the fire");
        ensure!(self.flame > 0.0 && self.linger > 0.0, "flame and linger are seconds and have to be above 0");
        let least = [self.heat, self.fuel, self.smoke, self.soot, self.swell, self.density, self.range, self.seconds];
        ensure!(least.iter().all(|v| *v >= 0.0), "heat, fuel, smoke, soot, swell and density must not be negative");
        ensure!((0.0..=1.0).contains(&self.ragged), "ragged goes from 0, an even fire, to 1, single tongues");
        Ok(())
    }
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct GlowDesc {
    pub at: Vec3,
    pub color: [f32; 3],
    pub power: f32,
    pub range: f32,
    pub flicker: f32,
    pub life: f32,
    pub delay: f32,
    pub fog: f32,
}
impl Default for GlowDesc {
    fn default() -> Self {
        Self {
            at: Vec3::ZERO,
            color: [1.0, 0.45, 0.14],
            power: 10.0,
            range: 12.0,
            flicker: 0.3,
            life: 0.0,
            delay: 0.0,
            fog: 1.0,
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct LampsDesc {
    pub count: u32,
    pub power: f32,
    pub range: f32,
    pub fog: f32,
}
impl Default for LampsDesc {
    fn default() -> Self {
        Self { count: 3, power: 20.0, range: 8.0, fog: 0.5 }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct NoiseDesc {
    pub name: String,
    #[serde(default = "one")]
    pub vol: f32,
    #[serde(default = "far")]
    pub range: f32,
}
fn one() -> f32 {
    1.0
}
fn far() -> f32 {
    30.0
}

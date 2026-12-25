use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct BoatDesc {
    pub size: [f32; 3],
    pub offset: Vec3,
    pub mass: f32,
    pub ballast: f32,
    pub bow: f32,
    pub speed: f32,
    pub accel: f32,
    pub turn: f32,
    pub skim: f32,
    pub wind: f32,
}
impl Default for BoatDesc {
    fn default() -> Self {
        Self {
            size: [4.0, 1.4, 0.7],
            offset: Vec3::ZERO,
            mass: 250.0,
            ballast: 0.25,
            bow: 2.2,
            speed: 3.5,
            accel: 1.2,
            turn: 40.0,
            skim: 0.0,
            wind: 1.0,
        }
    }
}
impl BoatDesc {
    pub fn half(&self, t: f32) -> f32 {
        self.size[1] * 0.5 * (1.0 - t.abs().powf(self.bow)).max(0.0)
    }
}

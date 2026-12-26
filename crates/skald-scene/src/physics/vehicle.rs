use crate::Origin;
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct WheelDesc {
    pub model: String,
    pub at: Vec3,
    pub radius: f32,
    pub steer: bool,
    pub drive: bool,
    pub turn: f32,
    #[serde(skip)]
    pub on: String,
}
impl Default for WheelDesc {
    fn default() -> Self {
        Self {
            model: String::new(),
            at: Vec3::ZERO,
            radius: 0.35,
            steer: false,
            drive: true,
            turn: 0.0,
            on: String::new(),
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct VehicleDesc {
    #[serde(skip)]
    pub origin: Option<Arc<Origin>>,
    pub name: String,
    pub body: String,
    pub wheel: Vec<WheelDesc>,
    pub power: f32,
    pub brake: f32,
    pub angle: f32,
    pub travel: f32,
    pub stiffness: f32,
    pub damping: f32,
    pub grip: f32,
    pub roll: f32,
}
impl Default for VehicleDesc {
    fn default() -> Self {
        Self {
            origin: None,
            name: String::new(),
            body: String::new(),
            wheel: vec![],
            power: 3000.0,
            brake: 6000.0,
            angle: 32.0,
            travel: 0.15,
            stiffness: 40.0,
            damping: 0.4,
            grip: 1.4,
            roll: 0.03,
        }
    }
}
impl VehicleDesc {
    pub fn check(&self) -> Result<()> {
        let n = &self.name;
        ensure!(!self.body.is_empty(), "vehicle '{n}': body is missing, the entity that drives");
        ensure!(!self.wheel.is_empty(), "vehicle '{n}': it needs at least one wheel");
        ensure!(self.wheel.iter().all(|w| w.radius > 0.0), "vehicle '{n}': every wheel needs a radius above 0");
        ensure!(self.travel > 0.0 && self.stiffness > 0.0, "vehicle '{n}': travel and stiffness must be above 0");
        Ok(())
    }
}

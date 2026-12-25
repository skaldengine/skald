mod cloth;
mod joint;
mod pin;
mod rope;
mod shift;
mod vehicle;
mod volume;

pub use cloth::ClothDesc;
pub use joint::JointDesc;
pub use pin::PinDesc;
pub use rope::ChainDesc;
pub(super) use shift::Move;
pub use vehicle::{VehicleDesc, WheelDesc};
pub use volume::VolumeDesc;

use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct PhysicsDesc {
    pub gravity: Vec3,
    pub steps: u32,
    pub iterations: usize,
    pub layers: BTreeMap<String, Vec<String>>,
    pub debris: usize,
    pub debris_time: f32,
    pub far: f32,
    pub hulls: Vec<String>,
}
impl Default for PhysicsDesc {
    fn default() -> Self {
        Self {
            gravity: Vec3::NEG_Y * 9.81,
            steps: 1,
            iterations: 4,
            layers: BTreeMap::new(),
            debris: 600,
            debris_time: 25.0,
            far: 0.0,
            hulls: vec![],
        }
    }
}

impl super::SceneDesc {
    pub(super) fn check_physics(&self) -> Result<()> {
        ensure!(self.physics.steps >= 1, "physics: steps is at least 1");
        ensure!(self.physics.far >= 0.0, "physics: far is a distance in metres, 0 turns it off");
        self.joint.iter().try_for_each(JointDesc::check)?;
        self.rope.iter().try_for_each(ChainDesc::check)?;
        self.cloth.iter().try_for_each(ClothDesc::check)?;
        self.vehicle.iter().try_for_each(VehicleDesc::check)?;
        self.volume.iter().try_for_each(VolumeDesc::check)
    }
}

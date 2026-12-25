use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct LadderDesc {
    pub height: f32,
    pub width: f32,
    pub step: f32,
    pub first: f32,
    pub round: f32,
}
impl Default for LadderDesc {
    fn default() -> Self {
        Self { height: 3.0, width: 0.44, step: 0.3, first: 0.3, round: 0.016 }
    }
}
impl LadderDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(
            self.height > 0.0 && self.width > 0.0 && self.step >= 0.05,
            "ladder: height and width have to be greater than 0, step at least 0.05 m"
        );
        Ok(())
    }
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct RopeDesc {
    pub length: f32,
    pub end: Option<Vec3>,
    pub climb: bool,
    pub radius: f32,
}
impl Default for RopeDesc {
    fn default() -> Self {
        Self { length: 0.0, end: None, climb: true, radius: 0.018 }
    }
}

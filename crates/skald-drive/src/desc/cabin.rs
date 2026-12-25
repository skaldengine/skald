use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct CabinDesc {
    pub wheel: String,
    pub at: Vec3,
    pub tilt: f32,
    pub driver: String,
    pub glass: String,
    pub clear: bool,
    pub glass_holds: f32,
    pub crank: String,
    pub crank_at: Vec3,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct WiperDesc {
    pub model: String,
    pub at: Vec3,
    pub rot: [f32; 3],
    pub reach: [f32; 2],
    pub swing: [f32; 2],
}
impl Default for WiperDesc {
    fn default() -> Self {
        let (reach, swing) = ([0.1, 0.56], [0.0, 100.0]);
        Self { model: String::new(), at: Vec3::ZERO, rot: [0.0; 3], reach, swing }
    }
}
impl WiperDesc {
    pub(super) fn check(&self, glass: &str) -> Result<()> {
        ensure!(!self.model.is_empty(), "every [[wiper]] needs model");
        ensure!(!glass.is_empty(), "a [[wiper]] needs cabin.glass, the panes it clears");
        let [a, b] = self.reach;
        ensure!(a >= 0.0 && b > a, "wiper.reach is two distances in metres, the smaller first");
        ensure!((self.swing[1] - self.swing[0]).abs() >= 1.0, "wiper.swing is two different angles in degrees");
        Ok(())
    }
}

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LampDesc {
    pub brake: String,
    pub front: String,
    pub reverse: String,
    pub glow: [f32; 2],
    pub beam: f32,
    pub beam_at: Vec3,
    pub breaks: f32,
}
impl Default for LampDesc {
    fn default() -> Self {
        let beam_at = Vec3::new(0.0, 0.65, -2.1);
        Self {
            brake: String::new(),
            front: String::new(),
            reverse: String::new(),
            glow: [0.12, 1.0],
            beam: 0.0,
            beam_at,
            breaks: 0.0,
        }
    }
}

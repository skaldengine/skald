use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct PinDesc {
    pub name: String,
    pub edge: String,
    pub at: Vec3,
    pub radius: f32,
    pub to: String,
}
impl Default for PinDesc {
    fn default() -> Self {
        Self { name: String::new(), edge: String::new(), at: Vec3::ZERO, radius: 0.05, to: String::new() }
    }
}
impl PinDesc {
    pub fn check(&self) -> anyhow::Result<()> {
        let known = ["", "top", "bottom", "left", "right", "front", "back", "corners"];
        anyhow::ensure!(known.contains(&&self.edge[..]), "pin: unknown edge '{}'. Allowed: {known:?}", self.edge);
        Ok(())
    }
}

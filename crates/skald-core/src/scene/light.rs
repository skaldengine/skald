//! `[fire]`: Feuer. Lampen stehen in `lamp`, Dunst in `mist`.
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct FireDesc {
    pub pos: Vec3,
    pub scale: f32,
    /// Leuchtkraft, 0 = aus
    pub power: f32,
    /// [1,1,1] = echte Flammenfarbe, sonst Geisterfeuer in dieser Farbe
    pub tint: [f32; 3],
}
impl Default for FireDesc {
    fn default() -> Self {
        Self { pos: Vec3::ZERO, scale: 1.0, power: 14.0, tint: [1.0; 3] }
    }
}

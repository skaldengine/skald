//! `[camera]`: wo die Kamera beim Start der Szene steht. Danach führt sie das Skript.
use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_render::Lens;

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct CamDesc {
    pub pos: Vec3,
    pub target: Vec3,
    pub fov: f32,
    pub focus: f32,
    pub aperture: f32,
    /// Scharf auf dieses Ding statt auf eine Entfernung: "name" oder "name:knochen"
    pub focus_on: String,
    pub lens: Lens,
}
impl Default for CamDesc {
    fn default() -> Self {
        Self {
            pos: Vec3::new(0.0, 2.0, 6.0),
            target: Vec3::Y,
            fov: 50.0,
            focus: 0.0,
            aperture: 0.0,
            focus_on: String::new(),
            lens: Lens::default(),
        }
    }
}

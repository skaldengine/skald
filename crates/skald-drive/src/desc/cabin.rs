//! Was man vom Auto sieht, aber nichts mit dem Fahren zu tun hat: Lenkrad, Mensch am Steuer, Leuchten.
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct CabinDesc {
    /// Modell des Lenkrads: Mitte im Ursprung, die Seite zum Fahrer zeigt nach +z
    pub wheel: String,
    pub at: Vec3,
    /// Grad, um die es nach vorn liegt
    pub tilt: f32,
    /// Modell des Menschen, in den Achsen des Autos. Die Kamera im Wagen sieht ihn nicht
    pub driver: String,
}

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LampDesc {
    pub brake: String,
    pub front: String,
    pub reverse: String,
    /// Leuchten der Bremse: `[mit Licht, beim Bremsen]`
    pub glow: [f32; 2],
}
impl Default for LampDesc {
    fn default() -> Self {
        Self { brake: String::new(), front: String::new(), reverse: String::new(), glow: [0.12, 1.0] }
    }
}

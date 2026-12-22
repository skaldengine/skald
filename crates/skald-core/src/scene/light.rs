//! `[[light]]`, `[fire]` und `[[mist]]`: Lampen, Feuer und Dunst.
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct LightDesc {
    pub pos: Vec3,
    pub color: [f32; 3],
    pub power: f32,
    /// Größe der Lichtquelle in Metern: größer = weichere Schatten
    pub radius: f32,
    pub range: f32,
    pub flicker: f32,
}
impl Default for LightDesc {
    fn default() -> Self {
        Self { pos: Vec3::Y, color: [1.0, 0.45, 0.14], power: 10.0, radius: 0.15, range: 18.0, flicker: 0.0 }
    }
}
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

/// Dunstschwaden in einem Ellipsoid, z. B. Gischt unter einem Wasserfall
#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct MistDesc {
    pub pos: Vec3,
    /// Halbe Ausdehnung in x, y, z
    pub size: Vec3,
    /// Dichte in der Mitte, 0.1 = Schleier, 1 = dichte Wolke
    pub density: f32,
    /// So schnell steigen die Schwaden, m/s
    pub rise: f32,
}
impl Default for MistDesc {
    fn default() -> Self {
        Self { pos: Vec3::ZERO, size: Vec3::splat(5.0), density: 0.15, rise: 0.2 }
    }
}

//! `[[mist]]`: örtlicher Dunst in einem Körper, z. B. Gischt unter einem Wasserfall oder Staub in einem Lichtstrahl.
use super::quat_deg;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_render::MistGpu;

#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MistShape {
    #[default]
    Ellipsoid,
    Box,
    /// Stehend, `size` ist Radius, halbe Höhe, Radius
    Cylinder,
    /// Spitze oben, `size` ist Radius am Boden, halbe Höhe, Radius
    Cone,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct MistDesc {
    pub shape: MistShape,
    pub pos: Vec3,
    /// Drehung in Grad: um y, x, z
    pub rot: [f32; 3],
    /// Halbe Ausdehnung in x, y, z
    pub size: Vec3,
    /// Dichte in der Mitte, 0.1 = Schleier, 1 = dichte Wolke
    pub density: f32,
    /// Breite des weichen Randes, 1 = bis zur Mitte. Ein Ellipsoid läuft immer weich aus
    pub soft: f32,
    /// 0 = gleichmäßig, 1 = ziehende Schwaden
    pub clumps: f32,
    /// So schnell steigen die Schwaden, m/s
    pub rise: f32,
    pub color: [f32; 3],
    /// Tanzende Staubkörner darin, 1 = viele
    pub dust: f32,
}
impl Default for MistDesc {
    fn default() -> Self {
        Self {
            shape: MistShape::Ellipsoid,
            pos: Vec3::ZERO,
            rot: [0.0; 3],
            size: Vec3::splat(5.0),
            density: 0.15,
            soft: 0.35,
            clumps: 1.0,
            rise: 0.2,
            color: [1.0; 3],
            dust: 0.0,
        }
    }
}
impl MistDesc {
    pub fn gpu(&self) -> MistGpu {
        let (q, s) = (quat_deg(self.rot), self.size.max(Vec3::splat(0.05)));
        MistGpu {
            pos: self.pos.into(),
            density: self.density,
            x: (q * Vec3::X / s.x).into(),
            rise: self.rise,
            y: (q * Vec3::Y / s.y).into(),
            kind: self.shape as u32,
            z: (q * Vec3::Z / s.z).into(),
            soft: self.soft,
            color: self.color,
            clumps: self.clumps,
            dust: self.dust,
            pad: [0; 3],
        }
    }
}

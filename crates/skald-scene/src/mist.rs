use super::quat_deg;
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use skald_render::MistGpu;

#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MistShape {
    #[default]
    Ellipsoid,
    Box,
    Cylinder,
    Cone,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct MistDesc {
    pub shape: MistShape,
    pub pos: Vec3,
    pub rot: [f32; 3],
    pub size: Vec3,
    pub density: f32,
    pub soft: f32,
    pub clumps: f32,
    pub rise: f32,
    pub color: [f32; 3],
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
        self.put(self.pos, quat_deg(self.rot))
    }
    pub fn gpu_on(&self, pos: Vec3, rot: Quat) -> MistGpu {
        self.put(pos + rot * self.pos, rot * quat_deg(self.rot))
    }
    fn put(&self, pos: Vec3, q: Quat) -> MistGpu {
        let s = self.size.max(Vec3::splat(0.05));
        MistGpu {
            pos: pos.into(),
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

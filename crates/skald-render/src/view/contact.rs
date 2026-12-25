use bytemuck::{Pod, Zeroable};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct ContactDesc {
    pub reach: f32,
    pub creep: f32,
    pub dirt: f32,
    pub damp: f32,
    pub litter: f32,
    pub dust: f32,
    pub dust_color: [f32; 3],
}
impl Default for ContactDesc {
    fn default() -> Self {
        Self { reach: 0.5, creep: 0.14, dirt: 0.6, damp: 0.5, litter: 0.0, dust: 0.0, dust_color: [0.30, 0.27, 0.23] }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct ContactGpu {
    pub img: [[u32; 3]; 2],
    pub size: [f32; 2],
    pub reach: f32,
    pub creep: f32,
    pub dirt: f32,
    pub damp: f32,
    pub dust_color: [f32; 3],
    pub dust: f32,
    pub litter: f32,
    pub pad: [f32; 3],
}
const _: () = assert!(std::mem::offset_of!(ContactGpu, dust_color) == 48 && size_of::<ContactGpu>() == 80);

impl ContactDesc {
    pub fn gpu(&self, img: [[u32; 3]; 2], size: [f32; 2]) -> ContactGpu {
        ContactGpu {
            img,
            size,
            reach: self.reach.clamp(0.0, 8.0),
            creep: self.creep.clamp(0.0, 4.0),
            dirt: self.dirt.clamp(0.0, 1.0),
            damp: self.damp.clamp(0.0, 1.0),
            dust_color: self.dust_color,
            dust: self.dust.clamp(0.0, 1.0),
            litter: self.litter.clamp(0.0, 1.0),
            pad: [0.0; 3],
        }
    }
}

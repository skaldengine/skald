//! Wie Dinge auf dem Boden stehen: `[env.contact]`. Shader: material_contact.slang
use bytemuck::{Pod, Zeroable};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct ContactDesc {
    /// So hoch steigen Feuchte und Schmutz am Fuß, in Metern
    pub reach: f32,
    /// So hoch kriecht der Boden selbst an steilen Seiten, in Metern. An flachen weiter
    pub creep: f32,
    /// Schmutz am Fuß, 0 bis 1
    pub dirt: f32,
    /// Feuchte am Fuß und in den Winkeln, 0 bis 1
    pub damp: f32,
    /// Was auf dem Boden liegt, liegt auch oben auf den Dingen, 0 bis 1
    pub litter: f32,
    /// Staub auf allem, was nach oben zeigt, 0 bis 1
    pub dust: f32,
    pub dust_color: [f32; 3],
}
impl Default for ContactDesc {
    fn default() -> Self {
        Self { reach: 0.5, creep: 0.14, dirt: 0.6, damp: 0.5, litter: 0.0, dust: 0.0, dust_color: [0.30, 0.27, 0.23] }
    }
}

/// Dasselbe für den Shader, dazu die Karten aus `frame/contact.rs`
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct ContactGpu {
    /// Höhe, Lagen und Neigung, erst nah, dann fern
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

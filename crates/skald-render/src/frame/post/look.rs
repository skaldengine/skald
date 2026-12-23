//! Geschmack des Spielers für die Karte. Gegenstück: shaders/post_look.slang
use crate::{Look, Vision};
use bytemuck::{Pod, Zeroable};
use skald_gpu::HdrSpace;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct LookGpu {
    bloom: f32,
    grain: f32,
    aberration: f32,
    vignette: f32,
    brightness: f32,
    gamma: f32,
    backdrop: f32,
    vision_strength: f32,
    vision: u32,
    hdr: u32,
    peak: f32,
    paper: f32,
}
impl LookGpu {
    /// `backdrop`: wie matt das Bild hinter einem Menü liegt, 0..1
    pub fn new(l: &Look, backdrop: f32, hdr: Option<HdrSpace>) -> Self {
        Self {
            bloom: l.bloom.max(0.0),
            grain: l.grain.max(0.0),
            aberration: l.aberration.max(0.0),
            vignette: l.vignette.max(0.0),
            brightness: l.brightness.clamp(0.1, 4.0),
            gamma: l.gamma.clamp(0.4, 2.5),
            backdrop: backdrop.clamp(0.0, 1.0),
            vision_strength: l.vision_strength,
            vision: l.vision as u32,
            hdr: hdr.map_or(0, |h| h as u32),
            peak: l.hdr.peak.max(l.hdr.paper),
            paper: l.hdr.paper.max(40.0),
        }
    }
    /// Braucht das fertige Bild noch den letzten Schritt?
    pub fn last_step(&self) -> bool {
        self.vision != Vision::Off as u32 || self.hdr != 0 || self.gamma != 1.0
    }
}

use super::casters::THINGS;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SightGpu {
    pub vp: [f32; 16],
    pub sides: [[f32; 4]; 5],
    pub to_light: [f32; 4],
    pub mid: [f32; 3],
    pub reach: f32,
    pub texel: f32,
    pub spread: f32,
    pub corner: [u32; 2],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct CascadeGpu {
    pub across: [f32; 4],
    pub down: [f32; 4],
    pub near: [f32; 4],
    pub busy: [f32; 4],
    pub heart: [f32; 3],
    pub texel: f32,
    pub reach: f32,
    pub range: f32,
    pub still: u32,
    pub moving: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct ShadesGpu {
    pub maps: u64,
    pub lamps: u64,
    pub of_lamp: u64,
    pub faces: u64,
    pub count: u32,
    pub size: u32,
    pub soft: u32,
    pub pad: u32,
}

#[derive(Default)]
pub struct Work {
    pub sights: Vec<SightGpu>,
    pub slots: Vec<(usize, f32)>,
    pub seeds: Vec<u32>,
}
impl Work {
    pub fn add(&mut self, slot: (usize, f32), sight: SightGpu, things: &[u32]) {
        let bits = (self.sights.len() as u32) << THINGS;
        self.seeds.extend(things.iter().map(|t| t | bits));
        self.slots.push(slot);
        self.sights.push(sight);
    }
}

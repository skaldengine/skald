use crate::Art;
use bytemuck::{Pod, Zeroable};
use std::sync::Arc;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct CardGpu {
    pub pos: [f32; 3],
    pub seed: f32,
    pub ax: [f32; 3],
    pub glow_power: f32,
    pub ay: [f32; 3],
    pub lit: f32,
    pub uv: [f32; 4],
    pub cell: [f32; 4],
    pub tint: [f32; 4],
    pub color: u32,
    pub normal: u32,
    pub glow: u32,
    pub flags: u32,
    pub flash: u32,
    pub dissolve: f32,
    pub sway: f32,
    pub back: [f32; 3],
}
pub const S_CRISP: u32 = 16;
pub const S_STILL: u32 = 32;

#[derive(Default)]
pub struct Cards {
    pub list: Vec<CardGpu>,
    pub solid: u32,
    pub art: Vec<Arc<Art>>,
}

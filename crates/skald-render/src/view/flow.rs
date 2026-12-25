use crate::EffectGust;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

pub const FLOW_TALL: f32 = 1.5;
pub const FLOWS: [usize; 5] = [0, 1, 2, 3, 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct FlowSource {
    pub pos: [f32; 3],
    pub heat: f32,
    pub half: [f32; 3],
    pub fuel: f32,
    pub back: [f32; 4],
    pub vel: [f32; 3],
    pub soot: f32,
    pub grain: f32,
    pub ragged: f32,
    pub seed: f32,
    pub ball: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowLook {
    pub burn: f32,
    pub soot: f32,
    pub swell: f32,
    pub cool: f32,
    pub fade: f32,
    pub rise: f32,
    pub swirl: f32,
    pub color: [f32; 3],
    pub density: f32,
    pub tint: [f32; 3],
    pub heat: f32,
}
impl Default for FlowLook {
    fn default() -> Self {
        Self {
            burn: 4.0,
            soot: 0.6,
            swell: 0.0,
            cool: 4.0,
            fade: 0.12,
            rise: 1.0,
            swirl: 1.0,
            color: [0.16; 3],
            density: 1.0,
            tint: [1.0; 3],
            heat: 1.0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct FlowView {
    pub id: u64,
    pub foot: Vec3,
    pub wide: f32,
    pub share: f32,
    pub wind: Vec3,
    pub look: FlowLook,
    pub sources: Vec<FlowSource>,
    pub gusts: Vec<EffectGust>,
}

use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct PoolGpu {
    pub area: [f32; 4],
    pub color: [f32; 3],
    pub clear: f32,
    pub deep: [f32; 3],
    pub waves: f32,
    pub foam: [f32; 3],
    pub reflect: f32,
    pub heights: [u32; 2],
    pub count: u32,
    pub behind: u32,
    pub glow: f32,
    pub flow: f32,
    pub at: [f32; 2],
}
#[derive(Clone, Debug)]
pub struct PoolView {
    pub gpu: PoolGpu,
    pub heights: Vec<f32>,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct WindGpu {
    pub color: [f32; 3],
    pub amount: f32,
    pub at: [f32; 2],
    pub wind: [f32; 2],
    pub between: [f32; 2],
    pub size: f32,
    pub lit: f32,
    pub kind: u32,
    pub sheets: u32,
}

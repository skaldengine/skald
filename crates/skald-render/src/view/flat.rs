use crate::{Art, PoolView, SparkView, WindGpu};
use bytemuck::{Pod, Zeroable};
use std::sync::Arc;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct SpriteGpu {
    pub pos: [f32; 2],
    pub ax: [f32; 2],
    pub ay: [f32; 2],
    pub uv: [f32; 4],
    pub cell: [f32; 4],
    pub tint: [f32; 4],
    pub color: u32,
    pub normal: u32,
    pub glow: u32,
    pub layer: u32,
    pub flags: u32,
    pub glow_power: f32,
    pub lit: f32,
    pub dissolve: f32,
    pub sway: f32,
    pub seed: f32,
    pub flash: u32,
    pub outline: u32,
    pub outline_width: f32,
    pub gloss: f32,
}
pub const S_REPEAT: u32 = 1;
pub const S_PLAIN: u32 = 2;
pub const S_DOT: u32 = 4;
pub const S_ADD: u32 = 8;
pub const S_MIRROR: u32 = 16;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct LayerGpu {
    pub tint: [f32; 4],
    pub haze: f32,
    pub blur: f32,
    pub ground: f32,
    pub ripple: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct GlimGpu {
    pub pos: [f32; 3],
    pub range: f32,
    pub color: [f32; 3],
    pub radius: f32,
    pub dir: [f32; 2],
    pub cone: [f32; 2],
    pub flags: u32,
    pub air: f32,
}
pub const G_SHADOW: u32 = 1;
pub const G_SUN: u32 = 2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Brush {
    Plain,
    Multiply,
    Effect(u32),
    Pool(u32),
    Air(u32),
    Sparks,
}
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub first: u32,
    pub count: u32,
    pub brush: Brush,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct FlatLook {
    pub shadows: [f32; 3],
    pub exposure: f32,
    pub lights: [f32; 3],
    pub contrast: f32,
    pub saturation: f32,
    pub bloom: f32,
    pub bloom_from: f32,
    pub vignette: f32,
    pub grain: f32,
    pub fringe: f32,
    pub heat: f32,
    pub mosaic: f32,
    pub scan: f32,
    pub bend: f32,
    pub flash: [f32; 4],
    pub iris_at: [f32; 2],
    pub iris: f32,
    pub shock_count: u32,
    pub shocks: [[f32; 4]; SHOCKS],
}
pub const SHOCKS: usize = 4;

#[derive(Clone, Debug)]
pub struct FlatView {
    pub art: Vec<Arc<Art>>,
    pub sprites: Vec<SpriteGpu>,
    pub runs: Vec<Run>,
    pub owner: Vec<u32>,
    pub effects: Vec<String>,
    pub values: Vec<[f32; 4]>,
    pub pools: Vec<PoolView>,
    pub airs: Vec<WindGpu>,
    pub sparks: SparkView,
    pub layers: Vec<LayerGpu>,
    pub glims: Vec<GlimGpu>,
    pub walls: Vec<[f32; 4]>,
    pub solid: Vec<[f32; 2]>,
    pub fit: Fit,
    pub at: [f32; 2],
    pub rest: [f32; 2],
    pub back: [[f32; 3]; 4],
    pub ambient: [f32; 3],
    pub haze: [f32; 3],
    pub air: f32,
    pub lit: bool,
    pub light_steps: u32,
    pub soak: f32,
    pub bounce: f32,
    pub look: FlatLook,
}

impl FlatView {
    pub fn empty(out: [u32; 2]) -> Self {
        Self {
            art: vec![],
            sprites: vec![],
            runs: vec![],
            owner: vec![],
            effects: vec![],
            values: vec![],
            pools: vec![],
            airs: vec![],
            sparks: SparkView::default(),
            layers: vec![LayerGpu { tint: [1.0; 4], haze: 0.0, blur: 0.0, ground: 1.0, ripple: 0.0 }],
            glims: vec![],
            walls: vec![],
            solid: vec![],
            fit: Fit::new(false, 10.0, 16.0, 1.0, 1.0, out),
            at: [0.0; 2],
            rest: [0.0; 2],
            back: [[0.0; 3]; 4],
            ambient: [1.0; 3],
            haze: [0.0; 3],
            air: 0.0,
            lit: false,
            light_steps: 0,
            soak: 0.0,
            bounce: 0.0,
            look: FlatLook { exposure: 1.0, contrast: 1.0, saturation: 1.0, ..Zeroable::zeroed() },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub pixel: bool,
    pub texels: f32,
    pub scale: f32,
    pub size: [f32; 2],
}
impl Fit {
    pub fn new(pixel: bool, height: f32, texels: f32, zoom: f32, detail: f32, out: [u32; 2]) -> Self {
        let (w, h) = (out[0].max(1) as f32, out[1].max(1) as f32);
        if pixel {
            let scale = (h / (height * texels) + 1e-3).floor().max(1.0) * zoom;
            return Self { pixel, texels, scale, size: [w / scale / texels, h / scale / texels] };
        }
        let size = [w / h * height / zoom, height / zoom];
        let texels = h / size[1] * detail;
        Self { pixel, texels, scale: 1.0 / detail, size }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pixels_stay_whole() {
        let f = Fit::new(true, 11.25, 16.0, 1.0, 1.0, [2560, 1440]);
        assert_eq!((f.scale, f.size), (8.0, [20.0, 11.25]));
        let f = Fit::new(true, 11.25, 16.0, 1.0, 1.0, [1280, 800]);
        assert_eq!((f.scale, f.size[1]), (4.0, 12.5));
        let f = Fit::new(false, 10.0, 16.0, 2.0, 0.5, [2000, 1000]);
        assert_eq!((f.size, f.texels, f.scale), ([10.0, 5.0], 100.0, 2.0));
    }
}

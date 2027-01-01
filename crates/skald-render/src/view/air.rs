use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use std::sync::Arc;

pub const AIR_SKY: u32 = 1;
pub const AIR_CLOUDS: u32 = 2;
pub const AIR_WEATHER: u32 = 4;
pub const AIR_SOIL: u32 = 8;
const NO_CLOUD: f32 = 0.01;

#[derive(Clone, Default)]
pub struct AirView {
    pub gpu: AirGpu,
    pub shelter: bool,
    pub soil: Option<Arc<Soil>>,
}
pub struct Soil {
    pub n: u32,
    pub corner: Vec2,
    pub step: f32,
    pub cells: Vec<[f32; 2]>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct AirGpu {
    pub on: u32,
    pub img: [u32; 15],
    pub sun_dir: [f32; 3],
    pub haze: f32,
    pub sun_light: [f32; 3],
    pub ozone: f32,
    pub moon_dir: [f32; 3],
    pub moon_age: f32,
    pub moon_light: [f32; 3],
    pub stars: f32,
    pub key_light: [f32; 3],
    pub altitude: f32,
    pub star_x: [f32; 3],
    pub night: f32,
    pub star_y: [f32; 3],
    pub glow: f32,
    pub star_z: [f32; 3],
    pub moon_size: f32,
    pub cloud_a: [f32; 4],
    pub cloud_b: [f32; 4],
    pub front: [f32; 3],
    pub front_width: f32,
    pub cloud_low: f32,
    pub cloud_high: f32,
    pub cloud_drift: [f32; 2],
    pub cloud_move: [f32; 2],
    pub shade_center: [f32; 2],
    pub shade_size: f32,
    pub bank_y: f32,
    pub bank_h: f32,
    pub bank: f32,
    pub lens: f32,
    pub gust: f32,
    pub flash_pos: [f32; 3],
    pub flash: f32,
    pub flash_color: [f32; 3],
    pub bow: f32,
    pub rain: f32,
    pub snow: f32,
    pub hail: f32,
    pub sand: f32,
    pub wet: f32,
    pub pool: f32,
    pub snow_depth: f32,
    pub snow_line: f32,
    pub autumn: f32,
    pub drip: f32,
    pub key_y: f32,
    pub melt: f32,
    pub wind: [f32; 2],
    pub drift: [f32; 2],
    pub rain_dir: [f32; 3],
    pub rain_speed: f32,
    pub rain_path: [f32; 3],
    pub roof_size: f32,
    pub roof_far_size: f32,
    pub soil_scale: f32,
    pub soil_corner: [f32; 2],
    pub sand_color: [f32; 3],
    pub dome_x: f32,
    pub snow_path: [f32; 3],
    pub dome_y: f32,
    pub cloud_lean: [f32; 2],
    pub dome_now: [f32; 2],
    pub roof_at: [f32; 4],
    pub roof_far_at: [f32; 4],
}
impl AirGpu {
    pub fn shades(&self) -> bool {
        self.cloud_a[0].max(self.cloud_b[0]) > NO_CLOUD
    }
    pub fn clouded(&self) -> bool {
        self.shades() || self.cloud_a[3].max(self.cloud_b[3]) > 0.0
    }
}
impl Default for AirGpu {
    fn default() -> Self {
        Self { rain_dir: [0.0, -1.0, 0.0], sand_color: [1.0; 3], ..Zeroable::zeroed() }
    }
}
const _: () = {
    assert!(std::mem::offset_of!(AirGpu, sun_dir) == 64);
    assert!(std::mem::offset_of!(AirGpu, front) == 224);
    assert!(std::mem::offset_of!(AirGpu, roof_far_at) + 16 == std::mem::size_of::<AirGpu>());
};

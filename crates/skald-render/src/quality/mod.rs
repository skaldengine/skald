mod look;
mod preset;
mod upscaler;

pub use look::{Hdr, Look, Vision};
pub use preset::PRESETS;
pub(crate) use upscaler::MODES;
pub use upscaler::{Upscaler, Upscaling};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rays {
    Off,
    Quarter,
    Half,
    #[default]
    Full,
}
impl Rays {
    pub fn stride(self) -> u32 {
        [0, 4, 2, 1][self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Off,
    Low,
    Medium,
    #[default]
    High,
    Ultra,
}
impl Level {
    pub fn of<T: Copy>(self, all: [T; 5]) -> T {
        all[self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Quality {
    pub scale: f32,
    pub gi: bool,
    pub lod: f32,
    pub fade: f32,
    pub sharpen: f32,
    pub shadows: Rays,
    pub indirect: Rays,
    pub indirect_reach: f32,
    pub reflections: Rays,
    pub reflection_reach: f32,
    pub reflection_rough: f32,
    pub samples: u32,
    pub bounces: u32,
    pub cache: bool,
    pub hit_shadows: bool,
    pub denoise: u32,
    pub fog: Level,
    pub water: Level,
    pub smoke: Level,
    pub hair: Level,
    pub weather: f32,
    pub particles: f32,
    pub plants: f32,
    pub grass: f32,
    pub masses_ms: f32,
    pub crowd: bool,
    pub textures: f32,
    pub memory: f32,
    pub effects: Level,
    pub reference: bool,
}
impl Default for Quality {
    fn default() -> Self {
        Self {
            scale: 0.67,
            gi: true,
            lod: 2.2,
            fade: 0.15,
            sharpen: 0.55,
            shadows: Rays::Full,
            indirect: Rays::Full,
            indirect_reach: 60.0,
            reflections: Rays::Full,
            reflection_reach: 80.0,
            reflection_rough: 0.62,
            samples: 1,
            bounces: 1,
            cache: false,
            hit_shadows: true,
            denoise: 4,
            fog: Level::High,
            water: Level::High,
            smoke: Level::High,
            hair: Level::High,
            weather: 1.0,
            particles: 1.0,
            plants: 1.0,
            grass: 0.0,
            masses_ms: 8.0,
            crowd: false,
            textures: 1.0,
            memory: 0.84,
            effects: Level::High,
            reference: false,
        }
    }
}
impl Quality {
    pub(crate) fn sparse(&self) -> bool {
        let one = |r: Rays| matches!(r, Rays::Full);
        self.samples > 1 || !one(self.shadows) || self.gi && !(one(self.indirect) && one(self.reflections))
    }
}

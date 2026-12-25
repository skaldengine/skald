use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Vision {
    #[default]
    Off,
    Protan,
    Deutan,
    Tritan,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Hdr {
    pub on: bool,
    pub peak: f32,
    pub paper: f32,
}
impl Default for Hdr {
    fn default() -> Self {
        Self { on: false, peak: 800.0, paper: 200.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    pub motion_blur: f32,
    pub depth_of_field: bool,
    pub bloom: f32,
    pub grain: f32,
    pub aberration: f32,
    pub vignette: f32,
    pub sharpness: f32,
    pub brightness: f32,
    pub gamma: f32,
    pub vision: Vision,
    pub vision_strength: f32,
    pub hdr: Hdr,
}
impl Default for Look {
    fn default() -> Self {
        Self {
            motion_blur: 0.0,
            depth_of_field: true,
            bloom: 1.0,
            grain: 1.0,
            aberration: 0.0,
            vignette: 1.0,
            sharpness: 1.0,
            brightness: 1.0,
            gamma: 1.0,
            vision: Vision::Off,
            vision_strength: 1.0,
            hdr: Hdr::default(),
        }
    }
}

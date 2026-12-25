use super::around::{FlowDesc, GlowDesc, LampsDesc, NoiseDesc, PushDesc, VolumeDesc};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_render::Shade;

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct EffectDesc {
    pub range: f32,
    pub ignites: f32,
    pub emitter: Vec<EmitterDesc>,
    pub volume: Vec<VolumeDesc>,
    pub flow: Option<FlowDesc>,
    pub push: Option<PushDesc>,
    pub light: Option<GlowDesc>,
    pub sound: Option<NoiseDesc>,
}
impl Default for EffectDesc {
    fn default() -> Self {
        Self {
            range: 60.0,
            ignites: 0.0,
            emitter: vec![],
            volume: vec![],
            flow: None,
            push: None,
            light: None,
            sound: None,
        }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum LookName {
    #[default]
    Smoke,
    Glow,
    Chunk,
    Spark,
    Flame,
    Drop,
    Leaf,
    Mote,
    Flash,
    Star,
    Shard,
    Paper,
    Bubble,
    Ring,
    Shell,
    Coin,
    Arc,
    Rune,
    Crack,
    Stain,
    Vortex,
    Zap,
    Haze,
    Shock,
}
impl LookName {
    pub fn lies(self) -> bool {
        use LookName::*;
        matches!(self, Ring | Arc | Rune | Crack | Stain | Vortex)
    }
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    #[default]
    Box,
    Ball,
    Ring,
    Surface,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Hit {
    #[default]
    None,
    Slide,
    Bounce,
    Land,
    Die,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum InWater {
    #[default]
    Ignore,
    Die,
    Float,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum When {
    #[default]
    Hit,
    End,
}

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum InFlow {
    Keep,
    Hide,
    Above,
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct EmitterDesc {
    pub name: String,
    pub look: LookName,
    pub shader: String,
    pub values: Shade,
    pub model: String,
    pub rate: f32,
    pub burst: u32,
    pub per_metre: f32,
    pub delay: f32,
    pub duration: f32,
    pub at: Vec3,
    pub shape: Shape,
    pub area: Vec3,
    pub vel: Vec3,
    pub spread: f32,
    pub outward: f32,
    pub inherit: f32,
    pub life: [f32; 2],
    pub size: [f32; 2],
    pub grow: Vec<[f32; 2]>,
    pub color: [f32; 4],
    pub colors: Vec<[f32; 5]>,
    pub palette: Vec<[f32; 3]>,
    pub fade: [f32; 2],
    pub gravity: f32,
    pub drag: f32,
    pub wind: f32,
    pub swirl: f32,
    pub swirl_size: f32,
    pub hit: Hit,
    pub bounce: f32,
    pub water: InWater,
    pub ground: f32,
    pub lit: Option<f32>,
    pub stretch: Option<f32>,
    pub spin: f32,
    pub sweep: f32,
    pub follow: f32,
    pub pull: f32,
    pub orbit: f32,
    pub pull_at: Vec3,
    pub pull_range: f32,
    pub sink: bool,
    pub trail: f32,
    pub trail_width: f32,
    pub light: Option<LampsDesc>,
    pub soft: f32,
    pub child: String,
    pub child_on: When,
    pub always: bool,
    pub in_flow: Option<InFlow>,
}
impl Default for EmitterDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            look: LookName::Smoke,
            shader: String::new(),
            values: Shade::new(),
            model: String::new(),
            rate: 0.0,
            burst: 0,
            per_metre: 0.0,
            delay: 0.0,
            duration: 0.0,
            at: Vec3::ZERO,
            shape: Shape::Box,
            area: Vec3::ZERO,
            vel: Vec3::ZERO,
            spread: 0.0,
            outward: 0.0,
            inherit: 0.0,
            life: [1.0, 2.0],
            size: [0.05, 0.1],
            grow: vec![],
            color: [1.0; 4],
            colors: vec![],
            palette: vec![],
            fade: [0.1, 0.5],
            gravity: 0.0,
            drag: 1.0,
            wind: 0.0,
            swirl: 0.0,
            swirl_size: 1.0,
            hit: Hit::None,
            bounce: 0.3,
            water: InWater::Ignore,
            ground: 0.0,
            lit: None,
            stretch: None,
            spin: 0.0,
            sweep: 170.0,
            follow: 0.0,
            pull: 0.0,
            orbit: 0.0,
            pull_at: Vec3::ZERO,
            pull_range: 0.0,
            sink: false,
            trail: 0.0,
            trail_width: 0.6,
            light: None,
            soft: 0.25,
            child: String::new(),
            child_on: When::Hit,
            always: false,
            in_flow: None,
        }
    }
}

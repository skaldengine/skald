use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BoneDesc {
    pub on: String,
    pub at: [f32; 2],
    pub to: Option<[f32; 2]>,
    pub loose: f32,
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct PartDesc {
    pub bone: String,
    pub rect: Option<[u32; 4]>,
    pub pin: Option<[f32; 2]>,
    pub angle: f32,
    pub order: Option<f32>,
    pub hidden: bool,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Bend {
    #[default]
    Front,
    Back,
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct ReachDesc {
    pub bones: Vec<String>,
    pub goal: String,
    pub bend: Bend,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Ease {
    #[default]
    Smooth,
    Linear,
    Step,
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct MotionDesc {
    pub secs: f32,
    pub once: bool,
    pub next: Option<String>,
    pub ease: Ease,
    pub blend: Option<f32>,
    pub over: bool,
    pub events: Vec<(f32, String)>,
    pub turn: BTreeMap<String, Vec<(f32, f32)>>,
    #[serde(rename = "move")]
    pub shift: BTreeMap<String, Vec<(f32, f32, f32)>>,
    pub grow: BTreeMap<String, Vec<(f32, f32, f32)>>,
    pub show: BTreeMap<String, Vec<(f32, String)>>,
}

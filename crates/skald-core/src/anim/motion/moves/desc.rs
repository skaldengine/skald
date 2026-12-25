use super::{blend::BlendDesc, when::NumDesc};
use crate::anim::motion::matching::MatchDesc;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Desc {
    pub start: String,
    #[serde(default)]
    pub to: Vec<EdgeDesc>,
    #[serde(default)]
    pub r#match: BTreeMap<String, MatchDesc>,
    pub state: BTreeMap<String, StateDesc>,
    #[serde(default)]
    pub layer: BTreeMap<String, LayerDesc>,
    #[serde(default)]
    pub mask: BTreeMap<String, BTreeMap<String, f32>>,
    #[serde(default)]
    pub event: Vec<EventDesc>,
    #[serde(default)]
    pub param: BTreeMap<String, f32>,
    #[serde(default)]
    pub body: BodyDesc,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct StateDesc {
    pub r#match: Option<String>,
    pub blend: Option<BlendDesc>,
    pub motion: Option<String>,
    #[serde(default)]
    pub rest: bool,
    pub upper: Option<String>,
    #[serde(default = "full")]
    pub upper_weight: f32,
    #[serde(default)]
    pub hips: f32,
    pub sync: Option<String>,
    #[serde(default)]
    pub to: Vec<EdgeDesc>,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct EdgeDesc {
    pub state: String,
    pub when: String,
    #[serde(default = "fade")]
    pub fade: f32,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct LayerDesc {
    pub motion: Option<String>,
    pub clip: Option<String>,
    pub blend: Option<BlendDesc>,
    #[serde(default = "all")]
    pub mask: String,
    #[serde(default)]
    pub add: bool,
    #[serde(default = "one")]
    pub weight: NumDesc,
    pub when: Option<String>,
    #[serde(default = "soon")]
    pub fade: f32,
    #[serde(default)]
    pub step: bool,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct EventDesc {
    pub motion: String,
    pub name: String,
    pub t: Option<f32>,
    pub foot: Option<String>,
}
#[derive(Clone, Copy, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct BodyDesc {
    pub lean: f32,
    pub slope: f32,
    pub stride: f32,
}
impl Default for BodyDesc {
    fn default() -> Self {
        Self { lean: 1.0, slope: 1.0, stride: 1.0 }
    }
}
fn full() -> f32 {
    1.0
}
fn fade() -> f32 {
    0.3
}
fn soon() -> f32 {
    0.2
}
fn all() -> String {
    "full".into()
}
fn one() -> NumDesc {
    NumDesc::Fixed(1.0)
}

use crate::{BuildInfo, SaveInfo};
use serde::Deserialize;
use skald_packages::Wish;
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct GameInfo {
    pub title: String,
    #[serde(default)]
    pub version: String,
    pub start: String,
    #[serde(default = "sixty")]
    pub fps: u32,
    #[serde(default)]
    pub gpu_budget_ms: f32,
    #[serde(default)]
    pub preload: Vec<String>,
    #[serde(default)]
    pub load: Load,
    #[serde(default = "terrain")]
    pub height: String,
    #[serde(default = "english")]
    pub language: String,
    #[serde(default)]
    pub languages: Vec<String>,
    #[serde(default)]
    pub save: SaveInfo,
    #[serde(default)]
    pub packages: BTreeMap<String, Wish>,
    #[serde(default)]
    pub build: BuildInfo,
}
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Load {
    #[default]
    All,
    Scene,
}
fn english() -> String {
    "en".into()
}
fn terrain() -> String {
    "terrain.hgt".into()
}
fn sixty() -> u32 {
    60
}

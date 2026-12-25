use super::{
    Where,
    rows::{Columns, parse},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

pub const MOST_GROUNDS: usize = 8;

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct GroundDesc {
    pub name: String,
    pub material: toml::Table,
    #[serde(default, rename = "where")]
    pub place: Where,
    #[serde(default)]
    pub sides: bool,
    #[serde(default = "blend")]
    pub blend: f32,
    #[serde(default)]
    pub soft: f32,
    #[serde(default)]
    pub heal: f32,
    #[serde(default)]
    pub wet: f32,
    #[serde(default = "one")]
    pub grip: f32,
    #[serde(default = "deep")]
    pub dig: f32,
    #[serde(default)]
    pub under: String,
}
fn deep() -> f32 {
    crate::dig::MOST
}
fn blend() -> f32 {
    0.35
}
fn one() -> f32 {
    1.0
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VolumeKind {
    Cave,
    Arch,
    Overhang,
    Rock,
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct VolumeDesc {
    pub kind: VolumeKind,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub off: bool,
    pub rows: String,
    #[serde(default)]
    pub above: bool,
    #[serde(default = "rough")]
    pub rough: f32,
    #[serde(default = "soft")]
    pub soft: f32,
    #[serde(default = "one")]
    pub tall: f32,
    #[serde(default = "floor")]
    pub floor: f32,
    #[serde(default)]
    pub ground: String,
    #[serde(default = "cell")]
    pub cell: f32,
}
fn rough() -> f32 {
    0.5
}
fn soft() -> f32 {
    1.5
}
fn floor() -> f32 {
    0.6
}
fn cell() -> f32 {
    0.5
}
impl VolumeDesc {
    pub fn points(&self) -> Result<Vec<[f32; 4]>> {
        let c = Columns { known: &["x", "y", "z", "radius"], least: 4 };
        let r = parse(&self.rows, "x y z radius", &c).with_context(|| format!("[[volume]] '{}'", self.name))?;
        ensure!(!r.is_empty(), "[[volume]] '{}': needs at least one row", self.name);
        Ok(r.iter().map(|r| std::array::from_fn(|k| r[k].unwrap_or(0.0))).collect())
    }
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RegionDesc {
    pub name: String,
    #[serde(rename = "where")]
    pub place: Where,
    #[serde(default)]
    pub mood: String,
    pub weather: Option<toml::Table>,
    #[serde(default)]
    pub sound: String,
    #[serde(default = "one")]
    pub volume: f32,
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct BiomeUse {
    pub file: String,
    #[serde(default, rename = "where")]
    pub place: Where,
    #[serde(default = "one")]
    pub share: f32,
    #[serde(default)]
    pub off: bool,
}

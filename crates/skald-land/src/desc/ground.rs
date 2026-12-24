//! `[[ground]]`: Arten von Boden. `[[volume]]`: Höhlen und Überhänge. `[[region]]`: Gegenden mit Namen.
use super::{
    Where,
    rows::{Columns, parse},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

/// Mehr Arten fasst eine Ecke des Geländes nicht
pub const MOST_GROUNDS: usize = 8;

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct GroundDesc {
    pub name: String,
    /// Eine Lage wie in `materials.toml`. Diese Kiste reicht sie nur weiter
    pub material: toml::Table,
    #[serde(default, rename = "where")]
    pub place: Where,
    /// Von allen Seiten gesehen statt nur von oben
    #[serde(default)]
    pub sides: bool,
    #[serde(default = "blend")]
    pub blend: f32,
    /// Tiefe der Spuren in Metern
    #[serde(default)]
    pub soft: f32,
    /// Meter je Minute, um die sie sich wieder füllen
    #[serde(default)]
    pub heal: f32,
    #[serde(default)]
    pub wet: f32,
    #[serde(default = "one")]
    pub grip: f32,
    /// So tief kommt man hier beim Graben, in Metern
    #[serde(default = "deep")]
    pub dig: f32,
    /// Name des Bodens, der dann zum Vorschein kommt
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
    /// x y z Radius
    pub rows: String,
    /// y zählt vom Boden an dieser Stelle
    #[serde(default)]
    pub above: bool,
    #[serde(default = "rough")]
    pub rough: f32,
    /// So weich geht es in den Boden über, in Metern
    #[serde(default = "soft")]
    pub soft: f32,
    /// Höhe im Verhältnis zur Breite
    #[serde(default = "one")]
    pub tall: f32,
    /// Höhle: So tief unter ihrer Mitte liegt der flache Boden, als Anteil des Radius. 1 = rund
    #[serde(default = "floor")]
    pub floor: f32,
    #[serde(default)]
    pub ground: String,
    /// Kante eines Würfels beim Vernetzen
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
    /// Wie `[weather]` in einer Szene
    pub weather: Option<toml::Table>,
    /// Klang, der hier überall zu hören ist
    #[serde(default)]
    pub sound: String,
    #[serde(default = "one")]
    pub volume: f32,
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct BiomeUse {
    /// `biomes/<file>.toml`
    pub file: String,
    #[serde(default, rename = "where")]
    pub place: Where,
    #[serde(default = "one")]
    pub share: f32,
    #[serde(default)]
    pub off: bool,
}

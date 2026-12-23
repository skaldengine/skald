//! `biomes/<name>.toml`: was auf dem Boden wächst und liegt.
use super::Where;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BiomeDesc {
    pub plant: Vec<PlantDesc>,
    pub grass: Vec<GrassDesc>,
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct PlantDesc {
    pub name: String,
    pub models: Vec<String>,
    #[serde(default = "spacing")]
    pub spacing: f32,
    #[serde(default = "one")]
    pub share: f32,
    #[serde(default)]
    pub clump: f32,
    #[serde(default, rename = "where")]
    pub place: Where,
    #[serde(default)]
    pub ground: Vec<String>,
    /// Wächst nur um diese Pflanze herum
    #[serde(default)]
    pub of: String,
    #[serde(default = "within")]
    pub within: [f32; 2],
    #[serde(default)]
    pub shy: BTreeMap<String, f32>,
    #[serde(default = "scale")]
    pub scale: [f32; 2],
    /// Wie sehr junge überwiegen, 0 bis 1
    #[serde(default)]
    pub young: f32,
    #[serde(default)]
    pub sink: f32,
    #[serde(default = "align")]
    pub align: f32,
    #[serde(default = "tilt")]
    pub tilt: f32,
    #[serde(default)]
    pub collide: f32,
    /// So weit reicht ihre Krone bei Größe 1. `None`: aus `spacing` geschätzt
    pub crown: Option<f32>,
    #[serde(default)]
    pub mesh: bool,
    /// So tief darf sie im Wasser stehen
    pub wade: Option<f32>,
    /// Liegt auch auf dem Boden von Höhlen
    #[serde(default)]
    pub inside: bool,
    #[serde(default = "yes")]
    pub wind: bool,
    #[serde(default = "yes")]
    pub rt: bool,
    #[serde(default = "far")]
    pub far: f32,
    /// Wie genau sie aus der Ferne gezeichnet wird
    #[serde(default = "one")]
    pub detail: f32,
    #[serde(default = "white")]
    pub tint: [f32; 3],
    /// Zweite Farbe: Jede Pflanze liegt irgendwo zwischen beiden, Nachbarn meist ähnlich
    pub tint_to: Option<[f32; 3]>,
    /// Wie verschieden Helligkeit und Farbton sind
    #[serde(default = "vary")]
    pub vary: f32,
    /// Breite im Verhältnis zur Höhe
    #[serde(default = "girth")]
    pub girth: [f32; 2],
    /// Um wie viel breiter sie wächst, wo sie frei steht
    #[serde(default = "spread")]
    pub spread: f32,
}
impl PlantDesc {
    /// Stößt man dagegen?
    pub fn hard(&self) -> bool {
        self.mesh || self.collide > 0.0
    }
}
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct GrassDesc {
    pub models: Vec<String>,
    #[serde(default = "per_m2")]
    pub per_m2: f32,
    /// Auf diesen Böden, leer = auf allen
    #[serde(default)]
    pub ground: Vec<String>,
    #[serde(default = "grass_far")]
    pub far: f32,
    #[serde(default = "one")]
    pub detail: f32,
    #[serde(default = "scale")]
    pub scale: [f32; 2],
    /// Größe der Flecken und ihr Anteil
    pub patches: Option<[f32; 2]>,
    #[serde(default = "grass_slope")]
    pub slope: f32,
    #[serde(default = "white")]
    pub tint: [f32; 3],
}
fn spacing() -> f32 {
    4.0
}
fn one() -> f32 {
    1.0
}
fn within() -> [f32; 2] {
    [0.5, 3.0]
}
fn scale() -> [f32; 2] {
    [0.8, 1.2]
}
fn vary() -> f32 {
    0.3
}
fn girth() -> [f32; 2] {
    [0.9, 1.1]
}
fn spread() -> f32 {
    0.2
}
fn align() -> f32 {
    0.2
}
fn tilt() -> f32 {
    4.0
}
fn yes() -> bool {
    true
}
fn far() -> f32 {
    200.0
}
fn white() -> [f32; 3] {
    [1.0; 3]
}
fn per_m2() -> f32 {
    6.0
}
fn grass_far() -> f32 {
    70.0
}
fn grass_slope() -> f32 {
    42.0
}

impl BiomeDesc {
    pub fn parse(text: &str) -> Result<Self> {
        let b: Self = toml::from_str(text)?;
        for (i, p) in b.plant.iter().enumerate() {
            let known = |n: &String| b.plant[..i].iter().any(|q| q.name == *n);
            ensure!(!p.models.is_empty(), "[[plant]] '{}' needs models", p.name);
            ensure!(p.spacing >= 0.15, "[[plant]] '{}': spacing below 0.15 m, use [[grass]] for that", p.name);
            ensure!(!known(&p.name), "[[plant]] '{}' exists twice", p.name);
            ensure!(p.girth[0] > 0.0 && p.girth[1] > 0.0, "[[plant]] '{}': girth has to be above 0", p.name);
            // Eine einzige Art ohne Sichtweite brächte die Schätzung durcheinander, wie viele überhaupt stehen
            ensure!(p.crown.is_none_or(|c| c >= 0.0), "[[plant]] '{}': crown is a radius in metres", p.name);
            ensure!(p.far > 0.0, "[[plant]] '{}': far has to be above 0, in metres", p.name);
            ensure!(
                p.place.cover.is_none() || p.far < crate::flora::TREE,
                "[[plant]] '{}' is itself what 'cover' measures (far >= 600). Use 'near' or 'noise'",
                p.name
            );
            for n in p.shy.keys().chain((!p.of.is_empty()).then_some(&p.of)) {
                ensure!(known(n), "[[plant]] '{}' refers to '{n}', which has to stand above it", p.name);
            }
        }
        for g in &b.grass {
            ensure!(!g.models.is_empty(), "[[grass]] needs models");
            ensure!(g.far > 0.0, "[[grass]]: far has to be above 0, in metres");
        }
        Ok(b)
    }
}

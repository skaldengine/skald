//! `[[layer]]`: eine Schicht der Form. Jede Art benutzt einen Teil der Schlüssel, die anderen meldet `LayerDesc::check`.
use super::{
    Where,
    rows::{Columns, parse},
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LayerKind {
    Tilt,
    Hills,
    Mountains,
    Rough,
    Crags,
    Peak,
    Plateau,
    Valley,
    Terraces,
    Cliff,
    SeaFloor,
    Image,
    Erosion,
    Slump,
    Smooth,
    River,
    Lake,
    Strokes,
}
impl LayerKind {
    /// Richtet sich nach dem Gefälle der Schichten davor
    pub fn leans(self) -> bool {
        self == Self::Crags
    }
    /// Braucht das ganze Land auf einmal und rechnet deshalb auf dem Raster
    pub fn whole(self) -> bool {
        matches!(self, Self::Erosion | Self::Slump | Self::Smooth | Self::River | Self::Lake)
    }
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Blend {
    #[default]
    Add,
    Set,
    Max,
    Min,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum StrokeMode {
    #[default]
    Raise,
    Flatten,
    Smooth,
    Paint,
    Plants,
}
/// Eine Zahl oder zwei
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum Span {
    One(f32),
    Two([f32; 2]),
}
impl Span {
    pub fn both(self) -> [f32; 2] {
        match self {
            Self::One(a) => [a, a],
            Self::Two(a) => a,
        }
    }
}

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LayerDesc {
    pub kind: LayerKind,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub off: bool,
    #[serde(default = "one")]
    pub strength: f32,
    #[serde(default)]
    pub blend: Blend,
    #[serde(default, rename = "where")]
    pub place: Where,
    pub seed: Option<u32>,
    pub height: Option<Span>,
    pub size: Option<f32>,
    pub octaves: Option<u32>,
    pub rough: Option<f32>,
    pub sharp: Option<f32>,
    /// Wie oft eine Stufe aussetzt
    pub broken: Option<f32>,
    pub warp: Option<f32>,
    pub at: Option<[f32; 2]>,
    pub radius: Option<f32>,
    #[serde(default)]
    pub area: Vec<[f32; 2]>,
    pub soft: Option<f32>,
    #[serde(default)]
    pub rows: String,
    pub width: Option<Span>,
    pub depth: Option<f32>,
    pub step: Option<f32>,
    #[serde(default)]
    pub file: String,
    pub span: Option<f32>,
    pub amount: Option<f32>,
    pub rock: Option<f32>,
    pub fine: Option<f32>,
    pub angle: Option<f32>,
    /// Fluss
    pub from: Option<[f32; 2]>,
    pub to: Option<[f32; 2]>,
    #[serde(default)]
    pub via: Vec<[f32; 2]>,
    pub valley: Option<f32>,
    pub wind: Option<f32>,
    /// Wie sehr er auf steilen Strecken in Stufen und Becken zerfällt
    pub steps: Option<f32>,
    /// See
    pub level: Option<f32>,
    /// Schlüssel für das `[[water]]`, das entsteht. Diese Kiste kennt sie nicht
    pub water: Option<toml::Table>,
    /// Wie ein Fluss klingt
    #[serde(default)]
    pub sound: String,
    /// Pinsel
    #[serde(default)]
    pub mode: StrokeMode,
    #[serde(default)]
    pub ground: String,
    #[serde(default)]
    pub kinds: Vec<String>,
}
fn one() -> f32 {
    1.0
}
/// Ein Pinselstrich: Ort, Radius, Stärke, Zielhöhe
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
    pub amount: f32,
    pub level: Option<f32>,
}

impl LayerDesc {
    pub fn new(kind: LayerKind) -> Self {
        Self {
            kind,
            name: String::new(),
            off: false,
            strength: 1.0,
            blend: Blend::Add,
            place: Where::default(),
            seed: None,
            height: None,
            size: None,
            octaves: None,
            rough: None,
            sharp: None,
            broken: None,
            warp: None,
            at: None,
            radius: None,
            area: vec![],
            soft: None,
            rows: String::new(),
            width: None,
            depth: None,
            step: None,
            file: String::new(),
            span: None,
            amount: None,
            rock: None,
            fine: None,
            angle: None,
            from: None,
            to: None,
            via: vec![],
            valley: None,
            wind: None,
            steps: None,
            level: None,
            water: None,
            sound: String::new(),
            mode: StrokeMode::Raise,
            ground: String::new(),
            kinds: vec![],
        }
    }
    /// Höhe, wo die Art nur eine kennt
    pub fn tall(&self, or: f32) -> f32 {
        self.height.map_or(or, |h| h.both()[1])
    }
    pub fn wide(&self, or: f32) -> f32 {
        self.width.map_or(or, |w| w.both()[0])
    }
    /// Punkte aus `rows` für Täler und Klippen
    pub fn line(&self) -> Result<Vec<[f32; 2]>> {
        let r = parse(&self.rows, "x z", &Columns { known: &["x", "z"], least: 2 })?;
        ensure!(r.len() >= 2, "needs at least two rows");
        Ok(r.iter().map(|r| [r[0].unwrap_or(0.0), r[1].unwrap_or(0.0)]).collect())
    }
    pub fn strokes(&self) -> Result<Vec<Stroke>> {
        let c = Columns { known: &["x", "z", "radius", "amount", "level"], least: 3 };
        let r = parse(&self.rows, "x z radius amount level", &c)?;
        let one = |r: &Vec<Option<f32>>| Stroke {
            x: r[0].unwrap_or(0.0),
            z: r[1].unwrap_or(0.0),
            radius: r[2].unwrap_or(1.0).max(0.01),
            amount: r[3].unwrap_or(1.0),
            level: r[4],
        };
        Ok(r.iter().map(one).collect())
    }
}

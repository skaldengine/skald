use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stuff {
    #[default]
    Stone,
    Wood,
    Clay,
    Glass,
    Metal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pattern {
    Cells,
    Star,
    Crumbs,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BreakDesc {
    #[serde(default)]
    pub kind: Stuff,
    #[serde(default = "pieces")]
    pub pieces: usize,
    #[serde(default)]
    pub inside: String,
    #[serde(default)]
    pub parts: bool,
    #[serde(default)]
    pub seed: u32,
    #[serde(default)]
    pub grain: Option<[f32; 3]>,
    #[serde(default = "one")]
    pub rough: f32,
    #[serde(default = "gap")]
    pub gap: f32,
    #[serde(default = "one")]
    pub strength: f32,
    #[serde(default)]
    pub density: f32,
    #[serde(default = "ground")]
    pub anchor: f32,
    #[serde(default, skip_serializing_if = "zero")]
    pub sheet: f32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub framed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<Pattern>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub of: BTreeMap<String, PartDesc>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub building: bool,
    #[serde(default = "margin", skip_serializing_if = "usual")]
    pub margin: f32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PartDesc {
    pub kind: Option<Stuff>,
    pub inside: Option<String>,
    pub strength: Option<f32>,
    pub density: f32,
    pub grain: Option<[f32; 3]>,
    pub rough: Option<f32>,
}
fn margin() -> f32 {
    2.0
}
fn usual(x: &f32) -> bool {
    *x == margin()
}
fn zero(x: &f32) -> bool {
    *x == 0.0
}
fn pieces() -> usize {
    24
}
fn one() -> f32 {
    1.0
}
fn gap() -> f32 {
    0.02
}
fn ground() -> f32 {
    0.06
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Grade {
    pub kind: Stuff,
    pub strength: f32,
    pub density: f32,
}

pub(super) struct Grit {
    pub stretch: f32,
    pub warp: f32,
    pub waves: f32,
    pub mixed: f32,
}

impl Stuff {
    pub(super) fn grit(self) -> Grit {
        let g = |stretch, warp, waves, mixed| Grit { stretch, warp, waves, mixed };
        match self {
            Stuff::Stone => g(1.0, 0.13, 1.1, 0.75),
            Stuff::Wood => g(7.0, 0.3, 1.5, 0.5),
            Stuff::Clay => g(1.0, 0.07, 0.7, 0.8),
            Stuff::Glass => g(1.0, 0.0, 1.0, 0.9),
            Stuff::Metal => g(1.6, 0.18, 0.8, 0.4),
        }
    }
    pub fn density(self) -> f32 {
        [2400.0, 620.0, 1900.0, 2500.0, 7800.0][self as usize]
    }
}

impl BreakDesc {
    pub(super) fn pattern(&self) -> Pattern {
        let glass = self.sheet > 0.0 && self.kind == Stuff::Glass;
        self.pattern.unwrap_or(if glass { Pattern::Star } else { Pattern::Cells })
    }
    pub(super) fn part(&self, material: &str) -> Self {
        let mut d = Self { of: BTreeMap::new(), ..self.clone() };
        let Some(p) = self.of.get(material) else { return d };
        d.kind = p.kind.unwrap_or(d.kind);
        d.density = if p.density > 0.0 || p.kind.is_some() { p.density } else { d.density };
        d.strength = p.strength.unwrap_or(d.strength);
        d.rough = p.rough.unwrap_or(d.rough);
        d.grain = p.grain.or(d.grain);
        d.inside = p.inside.clone().unwrap_or(d.inside);
        d
    }
    pub(super) fn grade(&self) -> Grade {
        let density = if self.density > 0.0 { self.density } else { self.kind.density() };
        Grade { kind: self.kind, strength: self.strength, density }
    }
    pub fn check(&self, name: &str) -> Result<()> {
        ensure!((2..=600).contains(&self.pieces), "{name}: pieces must be between 2 and 600");
        ensure!(self.rough >= 0.0 && self.gap >= 0.0, "{name}: rough and gap must not be negative");
        ensure!(self.strength > 0.0 && self.density >= 0.0, "{name}: strength must be above 0, density not below");
        let thin = self.sheet == 0.0 || (0.002..=0.2).contains(&self.sheet);
        ensure!(thin, "{name}: sheet is a thickness in metres, 0.002 to 0.2, or 0 for a closed model");
        ensure!((1.05..=50.0).contains(&self.margin), "{name}: margin must be between 1.05 and 50, 2 is usual");
        ensure!(self.of.is_empty() || self.parts, "{name}: 'of' is about separate parts of the mesh, add parts = true");
        for (m, p) in &self.of {
            let fine = p.strength.is_none_or(|s| s > 0.0) && p.density >= 0.0 && p.rough.is_none_or(|r| r >= 0.0);
            ensure!(fine, "{name}.of.{m}: strength must be above 0, density and rough not below");
        }
        ensure!(
            self.sheet > 0.0 || !self.framed && self.pattern.is_none(),
            "{name}: framed and pattern are for panes, give the thickness of the pane with sheet = 0.005"
        );
        Ok(())
    }
}

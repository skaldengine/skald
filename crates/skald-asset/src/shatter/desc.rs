//! `breakables.toml`: woraus ein Modell besteht und wie es bricht.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Vorgaben je Stoff. Alles davon darf ein Modell anders haben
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

/// Wie sich die Stücke einer Scheibe verteilen
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pattern {
    /// Große und kleine Stücke durcheinander
    Cells,
    /// Splitter um eine Mitte: Fensterglas
    Star,
    /// Gleich große Krümel: gehärtetes Glas
    Crumbs,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BreakDesc {
    #[serde(default)]
    pub kind: Stuff,
    /// Ungefähre Zahl der Bruchstücke
    #[serde(default = "pieces")]
    pub pieces: usize,
    /// Material der Bruchflächen, sonst das erste des Modells
    #[serde(default)]
    pub inside: String,
    /// Lose Teile des Netzes (Mauersteine, Bretter) bleiben ganz, solange die Zahl der Stücke reicht
    #[serde(default)]
    pub parts: bool,
    #[serde(default)]
    pub seed: u32,
    /// Holz: Richtung der Maserung. Ohne Angabe die längste Seite jedes Teils
    #[serde(default)]
    pub grain: Option<[f32; 3]>,
    /// Wie rau die Bruchflächen sind, 1 = üblich für den Stoff
    #[serde(default = "one")]
    pub rough: f32,
    /// Lose Teile mit höchstens diesem Abstand in m halten aneinander
    #[serde(default = "gap")]
    pub gap: f32,
    /// Festigkeit, 1 = üblich für den Stoff
    #[serde(default = "one")]
    pub strength: f32,
    /// kg/m³, 0 = üblich für den Stoff
    #[serde(default)]
    pub density: f32,
    /// Steht von selbst: Stücke, die bis auf diese Höhe in m herabreichen, halten im Boden. −1 = ist lose
    #[serde(default = "ground")]
    pub anchor: f32,
    // Was fehlt, steht auch nicht im Schlüssel der fertigen Stücke: So bleiben alte gültig
    /// Das Modell ist eine Haut ohne Rückseite, etwa eine Scheibe: So dick werden seine Stücke, in m
    #[serde(default, skip_serializing_if = "zero")]
    pub sheet: f32,
    /// Stücke am Rand der Scheibe halten dort fest, wie im Rahmen
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub framed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<Pattern>,
    /// Lose Teile, die vor allem aus diesem Material sind, haben einen eigenen Stoff: Balken in einer Steinmauer
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub of: BTreeMap<String, PartDesc>,
    /// Ein Bauwerk: Es kennt seine Last. Fehlt eine Stütze, bricht, was sie trug
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub building: bool,
    /// Ein Bauwerk hält so viel mehr aus, als es heil trägt
    #[serde(default = "margin", skip_serializing_if = "usual")]
    pub margin: f32,
}
/// `[haus.of.balken]`: Was fehlt, ist wie beim ganzen Modell, `density` wie beim Stoff üblich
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

/// Stoff eines Stücks
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Grade {
    pub kind: Stuff,
    pub strength: f32,
    /// kg/m³
    pub density: f32,
}

/// Wie ein Stoff bricht
pub(super) struct Grit {
    /// Streckung der Stücke entlang der Maserung
    pub stretch: f32,
    /// Verzug der Bruchflächen, Anteil an der Größe eines Stücks
    pub warp: f32,
    /// Wellen je Stück
    pub waves: f32,
    /// Wie ungleich groß die Stücke sind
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
    /// kg/m³
    pub fn density(self) -> f32 {
        [2400.0, 620.0, 1900.0, 2500.0, 7800.0][self as usize]
    }
}

impl BreakDesc {
    pub(super) fn pattern(&self) -> Pattern {
        let glass = self.sheet > 0.0 && self.kind == Stuff::Glass;
        self.pattern.unwrap_or(if glass { Pattern::Star } else { Pattern::Cells })
    }
    /// Beschreibung für ein loses Teil, das vor allem aus diesem Material ist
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
    /// Stoff, Festigkeit und Gewicht, wie das Spiel sie braucht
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

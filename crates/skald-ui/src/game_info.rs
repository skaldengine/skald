//! `game.toml`: Titel, erste Szene, Bildrate und was wann geladen wird.
use crate::{BuildInfo, SaveInfo};
use anyhow::{Result, ensure};
use serde::Deserialize;
use skald_packages::Wish;
use std::collections::BTreeMap;

/// `game.toml`
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct GameInfo {
    pub title: String,
    /// Fassung des Spiels, wie der Spieler sie sieht. Freier Text, nichts hängt von ihr ab
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub id: String,
    /// Szene beim Start
    pub start: String,
    #[serde(default = "sixty")]
    pub fps: u32,
    /// Zeit pro Bild auf der Grafikkarte, ab der der Dev-Modus warnt. 0 = aus `fps` berechnet
    #[serde(default)]
    pub gpu_budget_ms: f32,
    /// Modelle, die nur Skripte erzeugen und die deshalb in keiner Szene stehen
    #[serde(default)]
    pub preload: Vec<String>,
    /// "all": alles beim Start laden. "scene": nur, was die jetzige Szene braucht, der Rest beim Szenenwechsel
    #[serde(default)]
    pub load: Load,
    /// Höhenkarte des Geländes
    #[serde(default = "terrain")]
    pub height: String,
    /// Sprache, in der das Spiel geschrieben ist
    #[serde(default = "english")]
    pub language: String,
    /// Sprachen, die man wählen kann, jede mit einer Datei `texts/<sprache>.toml`
    #[serde(default)]
    pub languages: Vec<String>,
    /// Speichern: Fassung, Plätze, was die Szenen behalten
    #[serde(default)]
    pub save: SaveInfo,
    /// Pakete und die Fassung, die das Spiel verlangt
    #[serde(default)]
    pub packages: BTreeMap<String, Wish>,
    /// Wie `skald build` das Spiel verpackt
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
impl GameInfo {
    pub fn own(self, folder: &str) -> String {
        if self.id.is_empty() { folder.into() } else { self.id }
    }
    pub fn check(&self) -> Result<()> {
        let fits = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
        ensure!(
            self.id.chars().all(fits),
            "id is '{}', but it names a folder: use only the letters a to z, digits, _ and -",
            self.id
        );
        Ok(())
    }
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

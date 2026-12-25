//! `game.toml`: Titel, erste Szene, Bildrate und was wann geladen wird.
use crate::{BuildInfo, SaveInfo};
use anyhow::{Result, ensure};
use serde::Deserialize;
use skald_packages::{Version, Wish};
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
    #[serde(default)]
    pub engine: String,
    #[serde(default = "first")]
    pub format: u32,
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
impl GameInfo {
    pub const FORMAT: u32 = 2;

    pub fn newer(&self) -> Option<String> {
        let own = env!("CARGO_PKG_VERSION");
        (Version::of(&self.engine) > Version::of(own)).then(|| {
            format!(
                "This game was last used with Skald {}, this is Skald {own}: get the newer one if something is wrong",
                self.engine
            )
        })
    }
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
fn first() -> u32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_game_of_a_newer_skald_is_told() {
        let told = |engine: &str| {
            let text = format!("{engine}title = 'T'\nstart = 'a'\n");
            toml::from_str::<GameInfo>(&text).unwrap().newer().is_some()
        };
        assert!(told("engine = '999.0.0'\nformat = 2\n"));
        let own = format!("engine = '{}'\n", env!("CARGO_PKG_VERSION"));
        assert!(!told("") && !told("engine = '0.1.0'\n") && !told("engine = 'nightly'\n") && !told(&own));
    }
}

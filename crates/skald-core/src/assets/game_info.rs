//! `game.toml`: Titel, erste Szene, Bildrate und was wann geladen wird.
use super::BuildInfo;
use serde::Deserialize;

/// `game.toml`
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct GameInfo {
    pub title: String,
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
fn terrain() -> String {
    "terrain.hgt".into()
}
fn sixty() -> u32 {
    60
}

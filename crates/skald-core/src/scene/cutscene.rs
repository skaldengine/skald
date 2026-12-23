//! Zwischenszenen aus `cutscenes/*.toml`: Einstellungen, Kameraflüge, Text und Klang.
use serde::Deserialize;
use std::collections::BTreeMap;

/// Zwischenszene aus `cutscenes/*.toml`. Abgespielt wird sie in `skald/story`, hier wird sie geprüft.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutDesc {
    /// Schwarze Balken oben und unten, Vorgabe ja
    pub bars: Option<bool>,
    /// Bahnen für Wesen, die neben der Kamera durchs Bild ziehen: name = [[sekunde, x, y, z], …].
    /// Skripte lesen sie mit data().
    #[serde(default)]
    pub path: BTreeMap<String, Vec<[f32; 4]>>,
    pub shot: Vec<ShotDesc>,
}
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Point {
    /// "name" oder "name:knochen"
    Thing(String),
    At([f32; 3]),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShotDesc {
    /// Ohne Angabe bei Flügen: Zeit des letzten Punkts
    pub time: Option<f32>,
    pub from: Option<[f32; 3]>,
    pub to: Option<[f32; 3]>,
    pub look: Option<Point>,
    /// Flug durch viele Punkte statt from/to/look
    #[serde(default)]
    pub key: Vec<FlyKey>,
    pub look_off: Option<[f32; 3]>,
    pub look_to: Option<Point>,
    pub look_to_off: Option<[f32; 3]>,
    pub fov: Option<f32>,
    pub fov_to: Option<f32>,
    pub roll: Option<f32>,
    pub aperture: Option<f32>,
    pub focus: Option<Point>,
    /// Stimmung aus `moods/` ab dieser Einstellung, `""` = die der Szene. Danach gilt wieder die alte
    pub mood: Option<String>,
    pub mood_time: Option<f32>,
    /// Form der Unschärfe, wie `[camera.lens]`
    pub lens: Option<skald_render::Lens>,
    pub cut: Option<bool>,
    pub linear: Option<bool>,
    pub clear: Option<bool>,
    pub fade_in: Option<f32>,
    pub fade_out: Option<f32>,
    pub event: Option<String>,
    #[serde(default)]
    pub anim: Vec<CutAnim>,
    #[serde(default)]
    pub sound: Vec<CutSound>,
    #[serde(default)]
    pub line: Vec<CutLine>,
}
/// Punkt eines Kameraflugs. Nur `t` ist Pflicht (und mindestens zwei Punkte mit `pos`), alles andere läuft weich
/// zwischen den Punkten, die es nennen.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlyKey {
    pub t: f32,
    pub pos: Option<[f32; 3]>,
    pub look: Option<[f32; 3]>,
    pub fov: Option<f32>,
    pub roll: Option<f32>,
    pub aperture: Option<f32>,
    pub focus: Option<f32>,
    pub event: Option<String>,
    pub mood: Option<String>,
    pub mood_time: Option<f32>,
    /// Stimmung ab hier, z. B. `{ fog = 0.01 }`
    #[serde(default)]
    pub env: BTreeMap<String, toml::Value>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutAnim {
    pub who: String,
    pub clip: Option<String>,
    pub look: Option<String>,
    pub fade: Option<f32>,
    pub hold: Option<bool>,
    pub speed: Option<f32>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutSound {
    pub name: String,
    pub t: Option<f32>,
    pub vol: Option<f32>,
    pub pitch: Option<f32>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutLine {
    pub who: Option<String>,
    pub text: String,
    pub t: Option<f32>,
    pub secs: Option<f32>,
    pub voice: Option<String>,
}

//! Was in `effects/<name>.toml` stehen darf.
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Ein Effekt: mehrere Quellen, dazu Licht und Klang
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct EffectDesc {
    /// Weiter weg von der Kamera entsteht nichts, Meter
    pub range: f32,
    pub emitter: Vec<EmitterDesc>,
    pub light: Option<GlowDesc>,
    pub sound: Option<NoiseDesc>,
}
impl Default for EffectDesc {
    fn default() -> Self {
        Self { range: 60.0, emitter: vec![], light: None, sound: None }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum LookName {
    #[default]
    Smoke,
    Glow,
    Chunk,
    Spark,
    Flame,
    Drop,
    Leaf,
    Mote,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    #[default]
    Box,
    Ball,
    Ring,
}
/// Was beim Auftreffen auf Festes geschieht
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Hit {
    #[default]
    None,
    Slide,
    Bounce,
    Land,
    Die,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum InWater {
    #[default]
    Ignore,
    Die,
    Float,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum When {
    #[default]
    Hit,
    End,
}

/// Eine Quelle von Teilchen einer Art
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct EmitterDesc {
    pub name: String,
    pub look: LookName,
    /// Teilchen je Sekunde und auf einmal beim Beginn
    pub rate: f32,
    pub burst: u32,
    /// Sekunden bis zum Beginn, und wie lange die Quelle läuft, 0 = bis man sie anhält
    pub delay: f32,
    pub duration: f32,
    pub at: Vec3,
    pub shape: Shape,
    /// Halbe Kanten des Ortes, an dem sie entstehen
    pub area: Vec3,
    pub vel: Vec3,
    /// Zufälliges Tempo in alle Richtungen, und von der Mitte weg
    pub spread: f32,
    pub outward: f32,
    /// Von, bis
    pub life: [f32; 2],
    pub size: [f32; 2],
    /// Verlauf der Größe: [Anteil des Lebens, Faktor], …
    pub grow: Vec<[f32; 2]>,
    pub color: [f32; 4],
    /// Verlauf der Farbe, mal `color`: [Anteil des Lebens, r, g, b, a], …
    pub colors: Vec<[f32; 5]>,
    /// Anteil des Lebens zum Ein- und Ausblenden
    pub fade: [f32; 2],
    pub gravity: f32,
    /// Wie schnell sie das Tempo der Luft annehmen, je Sekunde
    pub drag: f32,
    /// Anteil des Windes
    pub wind: f32,
    /// Wirbel: Tempo in m/s, Größe in Metern
    pub swirl: f32,
    pub swirl_size: f32,
    pub hit: Hit,
    pub bounce: f32,
    pub water: InWater,
    /// So viel Farbe kommt vom Boden darunter
    pub ground: f32,
    /// Licht der Umgebung, 0 = leuchtet nur selbst. Vorgabe je nach Aussehen
    pub lit: Option<f32>,
    /// Länge in Flugrichtung als Weg in dieser Zeit, Sekunden
    pub stretch: Option<f32>,
    /// Umdrehung in Grad je Sekunde
    pub spin: f32,
    /// So weich läuft Rauch in Flächen hinein, Meter
    pub soft: f32,
    /// Effekt, der beim Aufprall oder am Ende entsteht
    pub child: String,
    pub child_on: When,
    /// Wird auf schwachen Karten nicht ausgedünnt
    pub always: bool,
}
impl Default for EmitterDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            look: LookName::Smoke,
            rate: 0.0,
            burst: 0,
            delay: 0.0,
            duration: 0.0,
            at: Vec3::ZERO,
            shape: Shape::Box,
            area: Vec3::ZERO,
            vel: Vec3::ZERO,
            spread: 0.0,
            outward: 0.0,
            life: [1.0, 2.0],
            size: [0.05, 0.1],
            grow: vec![],
            color: [1.0; 4],
            colors: vec![],
            fade: [0.1, 0.5],
            gravity: 0.0,
            drag: 1.0,
            wind: 0.0,
            swirl: 0.0,
            swirl_size: 1.0,
            hit: Hit::None,
            bounce: 0.3,
            water: InWater::Ignore,
            ground: 0.0,
            lit: None,
            stretch: None,
            spin: 0.0,
            soft: 0.25,
            child: String::new(),
            child_on: When::Hit,
            always: false,
        }
    }
}

/// Licht eines Effekts
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct GlowDesc {
    pub at: Vec3,
    pub color: [f32; 3],
    pub power: f32,
    pub range: f32,
    pub flicker: f32,
    /// Verlischt nach so vielen Sekunden, 0 = brennt, solange der Effekt läuft
    pub life: f32,
}
impl Default for GlowDesc {
    fn default() -> Self {
        Self { at: Vec3::ZERO, color: [1.0, 0.45, 0.14], power: 10.0, range: 12.0, flicker: 0.3, life: 0.0 }
    }
}
/// Klang beim Beginn
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct NoiseDesc {
    pub name: String,
    #[serde(default = "one")]
    pub vol: f32,
    #[serde(default = "far")]
    pub range: f32,
}
fn one() -> f32 {
    1.0
}
fn far() -> f32 {
    30.0
}

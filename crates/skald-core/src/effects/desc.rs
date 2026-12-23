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
    /// Gerechneter Rauch und Brand
    pub volume: Vec<VolumeDesc>,
    pub light: Option<GlowDesc>,
    pub sound: Option<NoiseDesc>,
}
impl Default for EffectDesc {
    fn default() -> Self {
        Self { range: 60.0, emitter: vec![], volume: vec![], light: None, sound: None }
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
    Flash,
    Star,
    Shard,
    Paper,
    Bubble,
    Haze,
    Shock,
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
    /// Dazu so viele je Meter, den die Quelle zurücklegt
    pub per_metre: f32,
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
    /// Anteil des Tempos der Quelle, den sie mitnehmen
    pub inherit: f32,
    /// Von, bis
    pub life: [f32; 2],
    pub size: [f32; 2],
    /// Verlauf der Größe: [Anteil des Lebens, Faktor], …
    pub grow: Vec<[f32; 2]>,
    pub color: [f32; 4],
    /// Verlauf der Farbe, mal `color`: [Anteil des Lebens, r, g, b, a], …
    pub colors: Vec<[f32; 5]>,
    /// Bis zu sechs Farben, mal `color`: Jedes Teilchen bekommt eine davon
    pub palette: Vec<[f32; 3]>,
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
            per_metre: 0.0,
            delay: 0.0,
            duration: 0.0,
            at: Vec3::ZERO,
            shape: Shape::Box,
            area: Vec3::ZERO,
            vel: Vec3::ZERO,
            spread: 0.0,
            outward: 0.0,
            inherit: 0.0,
            life: [1.0, 2.0],
            size: [0.05, 0.1],
            grow: vec![],
            color: [1.0; 4],
            colors: vec![],
            palette: vec![],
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

/// Bilderfolge aus `volumes/<file>.vol`
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct VolumeDesc {
    pub file: String,
    /// Mitte des Bodens
    pub at: Vec3,
    /// Höhe des Kastens in Metern
    pub height: f32,
    /// Dauer der Folge, bei einer Schleife die eines Umlaufs
    pub seconds: f32,
    /// Immer wieder von vorn, sonst einmal
    pub loops: bool,
    pub delay: f32,
    /// Helligkeit des Feuers und Dichte des Rauchs, 0 = keins
    pub heat: f32,
    pub density: f32,
    /// Farbe des Rauchs und des Feuers
    pub color: [f32; 3],
    pub tint: [f32; 3],
}
impl Default for VolumeDesc {
    fn default() -> Self {
        Self {
            file: String::new(),
            at: Vec3::ZERO,
            height: 3.0,
            seconds: 2.0,
            loops: false,
            delay: 0.0,
            heat: 1.0,
            density: 1.0,
            color: [0.2, 0.19, 0.18],
            tint: [1.0; 3],
        }
    }
}
impl VolumeDesc {
    /// Stelle in der Folge nach `age` Sekunden, `None` = noch nicht oder nicht mehr
    pub fn part(&self, age: f32) -> Option<f32> {
        let t = (age - self.delay) / self.seconds;
        if self.loops { (t >= 0.0).then(|| t.fract()) } else { (0.0..1.0).contains(&t).then_some(t) }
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
    /// Wie sehr es den Nebel erhellt
    pub fog: f32,
}
impl Default for GlowDesc {
    fn default() -> Self {
        Self { at: Vec3::ZERO, color: [1.0, 0.45, 0.14], power: 10.0, range: 12.0, flicker: 0.3, life: 0.0, fog: 1.0 }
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

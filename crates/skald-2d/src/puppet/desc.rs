//! `[bone.x]`, `[part.x]`, `[reach.x]` und `[motion.x]` in `sprites/<name>.toml`: eine Figur aus Teilen an Knochen.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Maße in Punkten, y nach oben, vom Fußpunkt der stehenden Figur aus
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct BoneDesc {
    /// Knochen, an dem dieser hängt
    pub on: String,
    pub at: [f32; 2],
    /// Sein anderes Ende. Ohne Angabe der Anfang des ersten Knochens an ihm
    pub to: Option<[f32; 2]>,
    /// Schwingt nach, 0 bis 1: Haar, Umhang, Schwanz
    pub loose: f32,
}
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct PartDesc {
    /// Ohne Angabe der Knochen mit seinem Namen, sonst der erste
    pub bone: String,
    /// Ausschnitt des Bildes in Punkten: links, oben, Breite, Höhe
    pub rect: Option<[u32; 4]>,
    /// Der Punkt des Ausschnitts, der auf dem Anfang des Knochens liegt, von oben links. Ohne Angabe oben in der Mitte
    pub pin: Option<[f32; 2]>,
    /// So weit ist das Teil im Bild gegen die stehende Figur gedreht
    pub angle: f32,
    /// Höheres liegt weiter vorn
    pub order: Option<f32>,
    /// Nur zum Tauschen da
    pub hidden: bool,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Bend {
    /// Bei hängenden Gliedern nach rechts, in Blickrichtung: Knie
    #[default]
    Front,
    /// Nach links: Ellbogen
    Back,
}
/// Ein oder zwei Knochen, deren Ende ein Ziel erreicht
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct ReachDesc {
    pub bones: Vec<String>,
    /// Knochen, zu dessen Anfang es geht. Ohne ihn gibt nur ein Skript ein Ziel
    pub goal: String,
    pub bend: Bend,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Ease {
    /// Weich durch alle Werte, ohne über einen hinauszuschießen
    #[default]
    Smooth,
    Linear,
    /// Springt von Wert zu Wert
    Step,
}
/// Bei allen Listen steht zuerst die Sekunde, danach der Wert
#[derive(Clone, Deserialize, Serialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct MotionDesc {
    pub secs: f32,
    pub once: bool,
    pub next: Option<String>,
    pub ease: Ease,
    /// Sekunden, in denen sie die vorige ablöst
    pub blend: Option<f32>,
    /// Läuft über einer anderen und bewegt nur, was sie nennt
    pub over: bool,
    pub events: Vec<(f32, String)>,
    /// Drehung gegen die stehende Figur in Grad, gegen den Uhrzeiger
    pub turn: BTreeMap<String, Vec<(f32, f32)>>,
    /// Verschiebung in Punkten
    #[serde(rename = "move")]
    pub shift: BTreeMap<String, Vec<(f32, f32, f32)>>,
    /// Größe in Breite und Höhe, 1 = wie gemalt
    pub grow: BTreeMap<String, Vec<(f32, f32, f32)>>,
    /// Anderes Bild für ein Teil: der Name des Teils, von dem es stammt, leer = keines
    pub show: BTreeMap<String, Vec<(f32, String)>>,
}

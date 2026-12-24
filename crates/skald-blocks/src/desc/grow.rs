//! Was auf und unter dem Boden entsteht: Gegenden, Erze, Bäume, Bauwerke, Höhlen.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Eine Gegend. Welche wo liegt, sagen Wärme und Feuchte: Es gilt die, deren Werte am nächsten liegen
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BiomeDesc {
    pub name: String,
    /// 0 bis 1
    pub warm: f32,
    pub moist: f32,
    /// Mittlere Höhe in Blöcken, dazu Hügel und schroffe Gipfel bis zu so vielen Blöcken
    pub base: f32,
    pub hills: f32,
    pub peaks: f32,
    /// So viele Meter ist ein Hügel lang
    pub wide: f32,
    /// Oberster Block, die darunter und wie viele es sind
    pub top: String,
    pub under: String,
    pub deep: i32,
    /// Oberster Block am Ufer und unter Wasser. Leer: wie `under`
    pub shore: String,
    /// Oberster Block in der Ferne, wo keine Bäume mehr einzeln stehen, etwa Laub für einen Wald
    pub far: String,
    pub tree: Vec<SeatDesc>,
    pub plant: Vec<PlantDesc>,
}
impl Default for BiomeDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            warm: 0.5,
            moist: 0.5,
            base: 48.0,
            hills: 10.0,
            peaks: 0.0,
            wide: 90.0,
            top: "grass".into(),
            under: "dirt".into(),
            deep: 3,
            shore: String::new(),
            far: String::new(),
            tree: vec![],
            plant: vec![],
        }
    }
}
/// Bäume einer Gegend
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SeatDesc {
    /// Name unter `[tree]`
    pub kind: String,
    /// Von hundert Plätzen im Abstand von 6 m sind so viele besetzt
    pub percent: f32,
}
/// Kleines, das auf dem obersten Block steht
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PlantDesc {
    pub block: String,
    /// Auf so vielen von hundert Blöcken
    pub percent: f32,
    /// 0 = gleichmäßig verstreut, 1 = nur in dichten Flecken
    pub patchy: f32,
}
/// Nester in der Tiefe
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OreDesc {
    pub block: String,
    /// Ersetzt nur diesen Block. Leer: den Fels der Welt
    #[serde(rename = "in")]
    pub within: String,
    /// Tiefste und höchste Schicht
    pub from: i32,
    pub to: i32,
    /// Blöcke je Nest, höchstens
    pub size: i32,
    /// Nester in jedem Würfel von 16 m
    pub nests: f32,
}
impl Default for OreDesc {
    fn default() -> Self {
        Self { block: String::new(), within: String::new(), from: 1, to: 64, size: 8, nests: 1.0 }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TreeForm {
    /// Kugelige Krone
    #[default]
    Round,
    /// Schichten, die nach oben kleiner werden
    Cone,
    /// Flacher Schirm auf hohem Stamm
    Wide,
    /// Nur ein Stamm, etwa ein Kaktus oder ein toter Baum
    Bare,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TreeDesc {
    pub log: String,
    pub leaves: String,
    /// Höhe des Stamms in Blöcken, von … bis …
    pub tall: [i32; 2],
    /// Halbmesser der Krone, höchstens 6
    pub crown: i32,
    pub form: TreeForm,
}
impl Default for TreeDesc {
    fn default() -> Self {
        Self { log: "log".into(), leaves: "leaves".into(), tall: [4, 6], crown: 2, form: TreeForm::Round }
    }
}
/// Ein Bauwerk aus Schichten, von unten nach oben, jede Zeile läuft nach Osten und die nächste liegt südlich davon
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BuildDesc {
    pub name: String,
    /// Zu jedem Zeichen ein Block. `.` lässt stehen, was da ist, ein Leerzeichen macht Luft
    pub key: BTreeMap<String, String>,
    pub layers: Vec<String>,
    /// So viele Meter sind es im Mittel bis zum nächsten
    pub every: f32,
    /// Nur in diesen Gegenden. Leer: in allen
    pub biome: Vec<String>,
    /// So viele Schichten stecken im Boden
    pub sunk: i32,
    /// Statt auf dem Boden: in dieser Tiefe, von … bis …
    pub depth: Option<[i32; 2]>,
    /// Darunter bis zum Boden mit diesem Block füllen, damit an einem Hang nichts in der Luft steht
    pub foot: String,
}
impl Default for BuildDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            key: BTreeMap::new(),
            layers: vec![],
            every: 400.0,
            biome: vec![],
            sunk: 0,
            depth: None,
            foot: String::new(),
        }
    }
}
/// Höhlen. 0 = keine
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CaveDesc {
    /// Lange Gänge: Anteil des Gesteins, 0 bis 1
    pub tunnels: f32,
    /// Große Hallen in der Tiefe
    pub halls: f32,
    /// So viele Meter ist ein Gang bis zur nächsten Biegung lang
    pub wide: f32,
    /// So viele Blöcke unter dem Boden beginnen sie. 0 = Manche haben einen Eingang von oben
    pub cover: i32,
}
impl Default for CaveDesc {
    fn default() -> Self {
        Self { tunnels: 0.5, halls: 0.3, wide: 40.0, cover: 0 }
    }
}

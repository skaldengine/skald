//! `[ragdoll]` in einer Figurendatei.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct RagdollDesc {
    /// Kraft der Muskeln, 1 = wie ein gesunder Mensch
    pub power: f32,
    /// So viel davon bleibt am Boden und nach dem Tod
    pub limp: f32,
    /// Ab diesem Stoß in m/s fällt sie von selbst um, 0 = nur, wenn ein Skript es sagt
    pub knock: f32,
    /// So viel eines Treffers schiebt den ganzen Körper, sodass sie Schritte machen muss
    pub stagger: f32,
    /// So viele Sekunden nach dem Liegenbleiben steht sie von selbst auf, ohne Angabe nie
    pub rise: Option<f32>,
    /// Bewegungen zum Aufstehen aus ihrer Datei in `anims/`, leer = die eingebauten
    pub rise_back: String,
    pub rise_front: String,
    /// Stoff für Klang und Staub, wenn sie aufschlägt
    pub material: String,
    /// Einzelne Knochen anders als gemessen
    pub part: BTreeMap<String, PartDesc>,
}
#[derive(Clone, Deserialize, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct PartDesc {
    /// Meter bei Größe 1
    pub radius: Option<f32>,
    /// Anteil am Gewicht
    pub mass: Option<f32>,
    /// Nm bei 80 kg
    pub power: Option<f32>,
    /// Grad: um die eigene Achse, zur Seite, nach vorne und hinten
    pub twist: Option<[f32; 2]>,
    pub side: Option<[f32; 2]>,
    pub bend: Option<[f32; 2]>,
}
impl Default for RagdollDesc {
    fn default() -> Self {
        Self {
            power: 1.0,
            limp: 0.05,
            knock: 0.0,
            stagger: 1.0,
            rise: None,
            rise_back: String::new(),
            rise_front: String::new(),
            material: "flesh".into(),
            part: BTreeMap::new(),
        }
    }
}

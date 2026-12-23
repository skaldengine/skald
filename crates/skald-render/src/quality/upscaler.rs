//! Was ein Menü über die Hochskalierer weiß und was der Spieler gewählt hat. Die Verfahren selbst stehen in
//! `frame/upscale`, `Renderer::upscalers` hält die Liste.
use serde::{Deserialize, Serialize};

/// Stufen vom schärfsten zum schnellsten Bild: Name und Renderauflösung im Verhältnis zur Ausgabe. Alle Verfahren
/// kennen dieselben, damit ein Wechsel des Verfahrens die Schärfe der Eingabe nicht ändert.
pub const MODES: [(&str, f32); 5] =
    [("native", 1.0), ("quality", 0.667), ("balanced", 0.588), ("performance", 0.5), ("ultra", 0.334)];

/// Ein Verfahren, wie es im Menü steht
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Upscaler {
    /// Name in den Einstellungen und auf dem Bildschirm
    pub id: String,
    pub label: String,
    pub modes: Vec<(String, f32)>,
    /// Bilder, die es zu jedem gerechneten dazuerfindet, z. B. [1, 2, 3]. Leer = kann es nicht
    pub frames: Vec<u32>,
    /// Woher es kommt oder welche Version es ist
    pub note: String,
    /// Warum es auf dieser Karte nicht geht. `None` = benutzbar
    pub missing: Option<String>,
}
impl Upscaler {
    pub fn scale(&self, mode: &str) -> Option<f32> {
        self.modes.iter().find(|m| m.0 == mode).map(|m| m.1)
    }
}

/// Was gewählt ist
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Upscaling {
    pub name: String,
    /// Stufe des Verfahrens, `auto` = die Auflösung folgt der Bildrate, `custom` = fester Anteil
    pub mode: String,
    /// Erfundene Bilder je gerechnetem, 0 = aus
    pub frames: u32,
}
impl Default for Upscaling {
    fn default() -> Self {
        Self { name: "skald".into(), mode: "auto".into(), frames: 0 }
    }
}

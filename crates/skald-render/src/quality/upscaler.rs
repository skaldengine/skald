//! Steckplatz für Hochskalierer. Wer einen mitbringt (FSR, XeSS, DLSS), trägt ihn in `Renderer::upscalers` ein und
//! liest in seinem Schritt, was in `Renderer::upscaling` gewählt ist.
use serde::{Deserialize, Serialize};

/// Ein Verfahren, wie es im Menü steht
#[derive(Clone, Debug, PartialEq)]
pub struct Upscaler {
    /// Name in den Einstellungen und auf dem Bildschirm
    pub id: String,
    pub label: String,
    /// Stufen vom schärfsten zum schnellsten Bild: Name und Renderauflösung im Verhältnis zur Ausgabe
    pub modes: Vec<(String, f32)>,
    /// Bilder, die es zu jedem gerechneten dazuerfindet, z. B. [1, 2, 3]. Leer = kann es nicht
    pub frames: Vec<u32>,
    /// Warum es auf dieser Karte nicht geht. `None` = benutzbar
    pub missing: Option<String>,
}
impl Upscaler {
    /// Das eigene Verfahren. Es geht immer
    pub fn own() -> Self {
        let modes = [("native", 1.0), ("quality", 0.67), ("balanced", 0.59), ("performance", 0.5), ("fastest", 0.34)];
        Self {
            id: "skald".into(),
            label: "Skald".into(),
            modes: modes.map(|(n, s)| (n.into(), s)).into(),
            frames: vec![],
            missing: None,
        }
    }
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

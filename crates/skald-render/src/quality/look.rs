//! Geschmack des Spielers: was am fertigen Bild geschieht. Ohne Einstellungen zeigt der Renderer das reine Bild der
//! Szene, damit Aufnahmen und Vergleiche nicht vom Benutzer abhängen.
use serde::{Deserialize, Serialize};

/// Farbsehschwäche, für die das Bild umgefärbt wird
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Vision {
    #[default]
    Off,
    /// Rot, Grün oder Blau wird schlecht unterschieden
    Protan,
    Deutan,
    Tritan,
}

/// Ausgabe für Bildschirme mit hohem Kontrast. Helligkeiten in Candela je Quadratmeter
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Hdr {
    pub on: bool,
    /// Hellste Stelle, die der Bildschirm zeigt
    pub peak: f32,
    /// Helligkeit von weißem Papier und weißer Schrift
    pub paper: f32,
}
impl Default for Hdr {
    fn default() -> Self {
        Self { on: false, peak: 800.0, paper: 200.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    /// Bewegungsunschärfe: Anteil des Bildabstands, in dem die Blende offen ist. 0 = aus, 0.5 = Film
    pub motion_blur: f32,
    pub depth_of_field: bool,
    /// Lichthof und Filmkorn, 1 = wie die Szene es vorsieht
    pub bloom: f32,
    pub grain: f32,
    /// Farbsäume am Bildrand
    pub aberration: f32,
    pub vignette: f32,
    /// Schärfen, 1 = wie die Stufe es vorsieht
    pub sharpness: f32,
    /// Helligkeit vor und Gamma nach der Tonkurve
    pub brightness: f32,
    pub gamma: f32,
    pub vision: Vision,
    pub vision_strength: f32,
    pub hdr: Hdr,
}
impl Default for Look {
    fn default() -> Self {
        Self {
            motion_blur: 0.0,
            depth_of_field: true,
            bloom: 1.0,
            grain: 1.0,
            aberration: 0.0,
            vignette: 1.0,
            sharpness: 1.0,
            brightness: 1.0,
            gamma: 1.0,
            vision: Vision::Off,
            vision_strength: 1.0,
            hdr: Hdr::default(),
        }
    }
}

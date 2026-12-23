//! Woran Figuren klettern: `rope` und `ladder` eines Dings.
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// `ladder = { height = 4 }` an einem Ding. Es steht am Fuß der Leiter, geklettert wird auf der Seite, zu der es blickt.
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct LadderDesc {
    pub height: f32,
    pub width: f32,
    /// Abstand der Sprossen und Höhe der ersten
    pub step: f32,
    pub first: f32,
    /// Radius einer Sprosse, darum schließen sich die Finger
    pub round: f32,
}
impl Default for LadderDesc {
    fn default() -> Self {
        Self { height: 3.0, width: 0.44, step: 0.3, first: 0.3, round: 0.016 }
    }
}
impl LadderDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(
            self.height > 0.0 && self.width > 0.0 && self.step >= 0.05,
            "ladder: height and width have to be greater than 0, step at least 0.05 m"
        );
        Ok(())
    }
}
/// `rope = { … }` an einem Ding mit einer Seilfigur. Es hängt an `pos`.
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct RopeDesc {
    /// Meter, 0 = so lang wie das Modell
    pub length: f32,
    /// Das andere Ende ist hier fest, sonst hängt es frei
    pub end: Option<Vec3>,
    /// Figuren können daran klettern
    pub climb: bool,
    pub radius: f32,
}
impl Default for RopeDesc {
    fn default() -> Self {
        Self { length: 0.0, end: None, climb: true, radius: 0.018 }
    }
}

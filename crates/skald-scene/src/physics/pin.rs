//! `pin` in `[[cloth]]`: wo ein Tuch festgemacht ist.
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Wo ein Tuch festgemacht ist
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct PinDesc {
    /// Name zum Lösen mit `cloth:unpin(name)`
    pub name: String,
    /// "top", "bottom", "left", "right", "front", "back": dieser Rand. "corners": die vier oberen und unteren Ecken
    pub edge: String,
    /// Stelle in den Achsen des Modells, wenn kein Rand genannt ist
    pub at: Vec3,
    /// Alle Punkte in diesem Umkreis in m, bei Rändern die Breite des Streifens
    pub radius: f32,
    /// Ding oder `ding/knochen`, leer = die Welt
    pub to: String,
}
impl Default for PinDesc {
    fn default() -> Self {
        Self { name: String::new(), edge: String::new(), at: Vec3::ZERO, radius: 0.05, to: String::new() }
    }
}
impl PinDesc {
    pub fn check(&self) -> anyhow::Result<()> {
        let known = ["", "top", "bottom", "left", "right", "front", "back", "corners"];
        anyhow::ensure!(known.contains(&&self.edge[..]), "pin: unknown edge '{}'. Allowed: {known:?}", self.edge);
        Ok(())
    }
}

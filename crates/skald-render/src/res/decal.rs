//! `decal` eines Materials: Was ein Aufkleber an der Fläche ändert, auf der er liegt.
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct DecalDesc {
    /// Wie stark Farbe, Relief, Rauheit und Metall die der Fläche ersetzen, 0..1
    pub color: f32,
    pub normal: f32,
    pub rough: f32,
    pub metal: f32,
    /// Nässe: dunkelt ab und glättet
    pub wet: f32,
    /// Der Rand läuft rund aus: Anteil des Halbmessers. 0 = nur die Form aus der Textur
    pub edge: f32,
    /// Wie sehr Rauschen den Rand und das Ausblenden zerfranst, 0..1
    pub ragged: f32,
    /// Bis zu diesem Winkel zur Wurfrichtung haftet er, in Grad
    pub angle: f32,
    /// Die Textur enthält so viele verschiedene Formen: Spalten, Zeilen
    pub cells: [u32; 2],
}
impl Default for DecalDesc {
    fn default() -> Self {
        Self {
            color: 1.0,
            normal: 1.0,
            rough: 1.0,
            metal: 1.0,
            wet: 0.0,
            edge: 0.0,
            ragged: 0.0,
            angle: 70.0,
            cells: [1, 1],
        }
    }
}

//! `boat` eines Dings: Maße und Fahrt eines Rumpfs.
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// `boat` eines Dings: ein Rumpf, der schwimmt und fährt. Vorn ist −z. Das Deck, auf dem Figuren stehen, ist der
/// `collider` des Dings und bewegt sich mit.
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct BoatDesc {
    /// Länge, Breite und Höhe des Rumpfs in Metern
    pub size: [f32; 3],
    /// Mitte des Rumpfs vom Ursprung des Modells aus
    pub offset: Vec3,
    pub mass: f32,
    /// Schwerpunkt unter der Mitte des Rumpfs, in Metern. Je tiefer, desto ruhiger liegt es
    pub ballast: f32,
    /// Form der Spitzen: 1 = Raute, 2 = Ruderboot, 6 = Kahn
    pub bow: f32,
    /// Schnellste Fahrt in m/s und Beschleunigung in m/s²
    pub speed: f32,
    pub accel: f32,
    /// Drehung bei voller Fahrt in Grad je Sekunde
    pub turn: f32,
    /// Hebt sich mit der Fahrt aus dem Wasser: 0 = schiebt sich hindurch, 1 = ein Rennboot, das darüber gleitet
    pub skim: f32,
    /// Wie sehr der Wind es treibt: 0 = gar nicht, 1 = wie sein Rumpf, mehr mit hohen Aufbauten
    pub wind: f32,
}
impl Default for BoatDesc {
    fn default() -> Self {
        Self {
            size: [4.0, 1.4, 0.7],
            offset: Vec3::ZERO,
            mass: 250.0,
            ballast: 0.25,
            bow: 2.2,
            speed: 3.5,
            accel: 1.2,
            turn: 40.0,
            skim: 0.0,
            wind: 1.0,
        }
    }
}
impl BoatDesc {
    /// Halbe Breite des Rumpfs, `t`: −1 am Bug, 1 am Heck
    pub fn half(&self, t: f32) -> f32 {
        self.size[1] * 0.5 * (1.0 - t.abs().powf(self.bow)).max(0.0)
    }
}

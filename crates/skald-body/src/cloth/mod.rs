//! Stoff an Knochenketten: Umhänge, Röcke, Haare, Riemen. Viele kleine Schritte mit je einer Runde Bedingungen
//! (XPBD, Macklin u. a. 2016 und „Small Steps“ 2019), dazu Luft an den Flächen, der Körper und der Boden.
mod air;
mod body;
mod net;
mod quad;
mod sim;
#[cfg(test)]
mod tests;

pub use body::Cone;
pub use net::Net;
pub use sim::{Cloth, Env};

use serde::Deserialize;

/// `[cloth.<name>]` in `characters/`
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct ClothDesc {
    /// kg/m²: Leichter Stoff fliegt im Wind, schwerer schwingt
    pub weight: f32,
    /// Gegen das Falten: 0 = Seide, 1 = Leder
    pub stiff: f32,
    /// So viel gibt er unter seinem eigenen Gewicht nach, 0.1 = ein Zehntel
    pub stretch: f32,
    /// Wie viel Wind und Fahrtwind er fängt
    pub air: f32,
    /// Anteil der Körperbewegung, der ihn sofort mitnimmt
    pub follow: f32,
    /// Abstand zu Körper und Boden, Meter bei 1,80 m
    pub thick: f32,
    /// Reibung an Körper und Boden
    pub rub: f32,
    /// So weit darf ein Punkt von seiner Ruhelage weg, als Anteil der Länge darüber
    pub room: f32,
    /// So viel seiner Breite behält er mindestens, wenn ihn etwas zusammenschiebt
    pub wide: f32,
    /// So weit geht, was auf einem Oberarm liegt, mit ihm: 0 = gar nicht, 1 = wie angenäht
    pub arms: f32,
}
impl Default for ClothDesc {
    fn default() -> Self {
        Self {
            weight: 0.5,
            stiff: 0.1,
            stretch: 0.0,
            air: 1.0,
            follow: 0.3,
            thick: 0.015,
            rub: 0.3,
            room: 0.9,
            wide: 0.5,
            arms: 0.0,
        }
    }
}

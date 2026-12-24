//! Was man vom Auto sieht, aber nichts mit dem Fahren zu tun hat: Lenkrad, Mensch am Steuer, Leuchten.
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
pub struct CabinDesc {
    /// Modell des Lenkrads: Mitte im Ursprung, die Seite zum Fahrer zeigt nach +z
    pub wheel: String,
    pub at: Vec3,
    /// Grad, um die es nach vorn liegt
    pub tilt: f32,
    /// Modell des Menschen, in den Achsen des Autos. Die Kamera im Wagen sieht ihn nicht
    pub driver: String,
    /// Modell der Scheiben, in den Achsen des Autos
    pub glass: String,
    /// Die Scheiben sind aus Glas (`glass = …` im Material): Sie bleiben auch von innen da, mit Tropfen und Wischern
    pub clear: bool,
    /// Stoß in m/s, bei dem alle Scheiben bersten, 0 = nie. Das Modell muss in `breakables.toml` stehen
    pub glass_holds: f32,
    /// Modell der Kurbel mit den Pedalen, Achse entlang x durch den Ursprung, und wo sie sitzt. Sie dreht nur, wer tritt
    pub crank: String,
    pub crank_at: Vec3,
}
/// Ein Scheibenwischer auf `cabin.glass`
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct WiperDesc {
    /// Arm und Blatt entlang +x, das Gelenk im Ursprung, das Glas auf der Seite von −z
    pub model: String,
    /// Gelenk in den Achsen des Autos
    pub at: Vec3,
    /// Drehung bei Winkel 0 in Grad, wie `rot` eines Dings
    pub rot: [f32; 3],
    /// Von wo bis wo das Blatt das Glas berührt, Meter vom Gelenk
    pub reach: [f32; 2],
    /// Winkel in Ruhe und am anderen Ende, Grad
    pub swing: [f32; 2],
}
impl Default for WiperDesc {
    fn default() -> Self {
        let (reach, swing) = ([0.1, 0.56], [0.0, 100.0]);
        Self { model: String::new(), at: Vec3::ZERO, rot: [0.0; 3], reach, swing }
    }
}
impl WiperDesc {
    pub(super) fn check(&self, glass: &str) -> Result<()> {
        ensure!(!self.model.is_empty(), "every [[wiper]] needs model");
        ensure!(!glass.is_empty(), "a [[wiper]] needs cabin.glass, the panes it clears");
        let [a, b] = self.reach;
        ensure!(a >= 0.0 && b > a, "wiper.reach is two distances in metres, the smaller first");
        ensure!((self.swing[1] - self.swing[0]).abs() >= 1.0, "wiper.swing is two different angles in degrees");
        Ok(())
    }
}

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LampDesc {
    pub brake: String,
    pub front: String,
    pub reverse: String,
    /// Leuchten der Bremse: `[mit Licht, beim Bremsen]`
    pub glow: [f32; 2],
    /// Stärke beider Scheinwerfer zusammen, 1 = 10 Candela. 0 = sie leuchten nur selbst
    pub beam: f32,
    pub beam_at: Vec3,
    /// Ab diesem Tempo eines Aufpralls vorn oder hinten gehen sie dort aus, m/s. 0 = nie
    pub breaks: f32,
}
impl Default for LampDesc {
    fn default() -> Self {
        let beam_at = Vec3::new(0.0, 0.65, -2.1);
        Self {
            brake: String::new(),
            front: String::new(),
            reverse: String::new(),
            glow: [0.12, 1.0],
            beam: 0.0,
            beam_at,
            breaks: 0.0,
        }
    }
}

//! Wärme und Abrieb eines Reifens: Rutschen heizt die Lauffläche, von dort geht es in den Kern, in Luft und Straße.
use crate::desc::TyreDesc;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Heat {
    /// Lauffläche und Kern, °C
    pub skin: f32,
    pub core: f32,
    /// 0 neu, 1 am Ende
    pub wear: f32,
}
impl Heat {
    /// Etwas unter der besten Temperatur, wie nach der Einführungsrunde
    pub fn warm(d: &TyreDesc) -> Self {
        let t = d.heat[0] - d.heat[1] * 0.12;
        Self { skin: t, core: t, wear: 0.0 }
    }
    /// `power`: Reibleistung in W, `size`: Masse des Reifens im Verhältnis zu dem eines Autos
    pub fn step(&mut self, d: &TyreDesc, power: f32, speed: f32, load: f32, wet: f32, size: f32, dt: f32) {
        const AIR: f32 = 22.0;
        // Walken wärmt auch ohne Rutschen
        let flex = load * speed * d.roll * 0.5;
        let (skin, core) = (1500.0 * size, 13000.0 * size);
        let to_core = (self.skin - self.core) * 90.0 * size;
        let water = wet.min(1.5) * 260.0;
        let cool = (self.skin - AIR) * (14.0 + 1.5 * speed + water) * size.sqrt();
        self.skin += (power * 0.55 - to_core - cool) / skin * dt;
        self.core += (to_core + flex) / core * dt;
        self.skin = self.skin.clamp(-30.0, 260.0);
        self.wear = (self.wear + power * dt * d.wear / (6.0e7 * size)).min(1.0);
    }
    /// Anteil der Haftung, der übrig bleibt
    pub fn grip(&self, d: &TyreDesc) -> f32 {
        let t = self.skin * 0.55 + self.core * 0.45;
        let off = (t - d.heat[0]) / d.heat[1].max(1.0);
        // Kalt fehlt weniger als überhitzt
        let k = if off < 0.0 { 0.11 } else { 0.16 };
        let worn = 1.0 - 0.10 * self.wear - 0.25 * crate::smooth(0.85, 1.0, self.wear);
        (1.0 - (k * off * off).min(0.3)) * worn
    }
}

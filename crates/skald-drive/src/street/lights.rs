//! Ampeln: allein eine Frage der Uhrzeit. So stimmen sie überall überein, auch nach einem Rücksprung.
use super::net::Node;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    Green,
    Yellow,
    Red,
}
impl Light {
    pub fn word(self) -> &'static str {
        match self {
            Self::Green => "green",
            Self::Yellow => "yellow",
            Self::Red => "red",
        }
    }
}
/// Solange haben alle Rot, bis die Kreuzung frei ist, s
const CLEAR: f32 = 1.5;

impl Node {
    /// `k`: Nummer der Kreuzung, damit nicht alle zugleich schalten
    pub fn light(&self, k: usize, arm: usize, now: f64) -> Light {
        let part = f64::from(self.green + self.yellow + CLEAR);
        let t = (now + k as f64 * 7.3).rem_euclid(part * f64::from(self.phases.max(1)));
        let phase = (t / part) as u32;
        let left = (t - f64::from(phase) * part) as f32;
        match self.arms.get(arm) {
            Some(a) if a.phase == phase && left < self.green => Light::Green,
            Some(a) if a.phase == phase && left < self.green + self.yellow => Light::Yellow,
            _ => Light::Red,
        }
    }
}

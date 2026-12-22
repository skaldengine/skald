//! Eingaben als Daten: aus Tastatur, Controller, Bot oder Aufzeichnung. Dadurch ist jeder Lauf wiederholbar.
mod replay;

pub use replay::Replay;

use glam::Vec2;

pub const ACTIONS: [&str; 16] = [
    "attack", "heavy", "dodge", "jump", "lock", "use", "heal", "sprint", "pause", "skip", "block", "left", "right",
    "up", "down", "walk",
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Sekunden seit dem letzten Bild
    pub dt: f32,
    /// x = rechts, y = vorne
    pub mv: Vec2,
    /// Kameradrehung in Grad für dieses Bild
    pub look: Vec2,
    pub down: u16,
    /// Controller statt Tastatur
    pub pad: bool,
}
impl Input {
    pub fn action(name: &str) -> Option<u16> {
        ACTIONS.iter().position(|a| *a == name).map(|i| 1 << i)
    }
    pub fn set(&mut self, name: &str) {
        self.down |= Self::action(name).unwrap_or(0);
    }
}

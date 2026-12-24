//! Eingaben als Daten: aus Tastatur, Controller, Bot oder Aufzeichnung. Dadurch ist jeder Lauf wiederholbar.
mod actions;
pub mod button;
mod cells;
mod line;
mod replay;
mod seat;

pub use actions::{Action, Actions, Device, Group, LookSpeed, PULLS};
pub use cells::{CellRead, Cells};
pub use replay::Replay;
pub use seat::{SEATS, Seat, Seats};

use glam::Vec2;

/// Ein Bit je Handlung aus [`Actions`]
pub type Bits = u128;

/// Die ältesten Handlungen, in jedem Spiel an derselben Stelle. Alle stehen in [`Actions`]
pub const ACTIONS: [&str; 16] = [
    "attack", "heavy", "dodge", "jump", "lock", "use", "heal", "sprint", "pause", "skip", "block", "left", "right",
    "up", "down", "walk",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Input {
    /// Sekunden seit dem letzten Bild
    pub dt: f32,
    /// x = rechts, y = vorne
    pub mv: Vec2,
    /// Kameradrehung in Grad für dieses Bild
    pub look: Vec2,
    pub down: Bits,
    /// Controller statt Tastatur
    pub pad: bool,
    /// Mauszeiger auf dem Bild bei 1080 Zeilen, solange er sichtbar ist
    pub at: Option<Vec2>,
    /// Rasten des Mausrads in diesem Bild, nach oben positiv
    pub wheel: f32,
    /// Stufenlose Handlungen, 0 bis 1
    pub pull: [f32; PULLS],
    /// Dasselbe noch einmal je Gerät, sobald ein Skript danach fragt: `input:apart(true)`
    pub seats: Seats,
    /// Zellen aus Rechenschritten des Spiels, nach denen ein Skript gefragt hat: `world:cell(…)`
    pub cells: Cells,
}
impl Input {
    /// Eine der eingebauten Handlungen aus [`ACTIONS`]
    pub fn action(name: &str) -> Option<Bits> {
        ACTIONS.iter().position(|a| *a == name).map(|i| 1 << i)
    }
    pub fn set(&mut self, name: &str) {
        self.down |= Self::action(name).unwrap_or(0);
    }
}

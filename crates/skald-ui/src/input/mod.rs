mod actions;
pub mod button;
mod cells;
mod deaf;
mod finger;
mod line;
mod replay;
mod seat;
pub mod steer;
mod touch;

pub use actions::{Action, Actions, Device, Group, LookSpeed, PULLS};
pub use cells::{CellRead, Cells};
pub use deaf::Deaf;
pub use finger::Finger;
pub use replay::Replay;
pub use seat::{SEATS, Seat, Seats};
pub use skald_wheel::{self as wheel, Force, PLAYERS};
pub use touch::Touch;

use glam::Vec2;

pub type Bits = u128;

pub const ACTIONS: [&str; 16] = [
    "attack", "heavy", "dodge", "jump", "lock", "use", "heal", "sprint", "pause", "skip", "block", "left", "right",
    "up", "down", "walk",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Input {
    pub dt: f32,
    pub mv: Vec2,
    pub look: Vec2,
    pub down: Bits,
    pub pad: bool,
    pub rim: bool,
    pub touch: bool,
    pub at: Option<Vec2>,
    pub wheel: f32,
    pub steer: Option<f32>,
    pub steer_turn: Option<[f32; 2]>,
    pub pull: [f32; PULLS],
    pub seats: Seats,
    pub cells: Cells,
}
impl Input {
    pub fn action(name: &str) -> Option<Bits> {
        ACTIONS.iter().position(|a| *a == name).map(|i| 1 << i)
    }
    pub fn last(&self) -> Device {
        match (self.pad, self.rim) {
            (false, _) => Device::Keys,
            (true, false) => Device::Pad,
            (true, true) => Device::Wheel,
        }
    }
    pub fn set(&mut self, name: &str) {
        self.down |= Self::action(name).unwrap_or(0);
    }
}

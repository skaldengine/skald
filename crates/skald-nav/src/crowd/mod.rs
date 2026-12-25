mod grid;
mod jam;
mod orca;

pub use grid::Grid;
pub use jam::Jam;
pub use orca::avoid;

use glam::Vec2;

#[derive(Clone, Copy, Debug)]
pub struct Mate {
    pub at: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub share: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Ways {
    pub at: Vec2,
    pub vel: Vec2,
    pub want: Vec2,
    pub radius: f32,
    pub top: f32,
    pub ahead: f32,
    pub wall: f32,
}

//! Einander ausweichen (ORCA, van den Berg u. a. 2011): Jeder sucht die Geschwindigkeit, die seiner gewünschten am
//! nächsten ist und in den nächsten Sekunden niemanden trifft. Beide tun die Hälfte, darum zittert niemand.
mod grid;
mod jam;
mod orca;

pub use grid::Grid;
pub use jam::Jam;
pub use orca::avoid;

use glam::Vec2;

/// Jemand in der Nähe, x und z als Ebene
#[derive(Clone, Copy, Debug)]
pub struct Mate {
    pub at: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    /// Anteil am Ausweichen, den ich übernehme: 0.5, wenn der andere mitmacht, 1, wenn er stur geht
    pub share: f32,
}
/// Wer ausweicht und wohin er will
#[derive(Clone, Copy, Debug)]
pub struct Ways {
    pub at: Vec2,
    pub vel: Vec2,
    pub want: Vec2,
    pub radius: f32,
    /// Schneller wird er nicht
    pub top: f32,
    /// So viele Sekunden schaut er voraus, bei anderen und bei Wänden
    pub ahead: f32,
    pub wall: f32,
}

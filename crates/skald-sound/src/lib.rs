mod board;
pub mod clip;
#[cfg(feature = "device")]
mod device;
#[cfg(not(feature = "device"))]
#[path = "device/none.rs"]
mod device;
pub mod dsp;
pub mod look;
pub mod mixer;
pub mod synth;
pub mod talk;

pub use board::{Board, Target};
pub use clip::{Library, Source};
pub use device::names as devices;

pub const RATE: u32 = 48000;
pub const BLOCK: usize = 256;
pub const SPEED: f32 = 343.0;

pub fn gain(db: f32) -> f32 {
    if db <= -90.0 { 0.0 } else { 10f32.powf(db / 20.0) }
}
pub fn db(g: f32) -> f32 {
    20.0 * g.max(1e-6).log10()
}

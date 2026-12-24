//! Ton: Mischer mit Raumklang, eigene Klangerzeuger, Dateien lesen und schreiben, Bilder vom Klang.
//! Weiß nichts von Spiel und Welt. Das Spiel schickt über [`Board`] Aufträge, der Mischer rechnet sie in Blöcken
//! ab: auf dem Thread des Ausgabegeräts oder, für Filme und Prüfungen, genau dann, wenn jemand den Ton abholt.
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

/// Abtastungen je Sekunde und Kanal, überall im Mischer
pub const RATE: u32 = 48000;
/// So viele Abtastungen rechnet der Mischer höchstens am Stück
pub const BLOCK: usize = 256;
/// Schall in Luft (m/s)
pub const SPEED: f32 = 343.0;

/// Dezibel in einen Faktor
pub fn gain(db: f32) -> f32 {
    if db <= -90.0 { 0.0 } else { 10f32.powf(db / 20.0) }
}
/// Faktor in Dezibel, Stille ist -120
pub fn db(g: f32) -> f32 {
    20.0 * g.max(1e-6).log10()
}

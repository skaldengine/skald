//! Landschaften im Bild: Kacheln kommen und gehen neben dem Spiel, alle mit denselben Dreiecken. Wie der Boden aussieht,
//! rechnet `shaders/land.slang` je Bildpunkt aus. Ohne Land läuft nichts davon.
mod hands;
mod look;
mod pack;
mod slots;
mod stream;

pub(crate) use look::LandGpu;
pub use look::{GroundLook, LandLook};
pub use stream::LandStream;

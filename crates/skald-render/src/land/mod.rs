//! Landschaften im Bild: Kacheln kommen und gehen neben dem Spiel, alle mit denselben Dreiecken. Wie der Boden aussieht,
//! rechnet `shaders/land.slang` je Bildpunkt aus. Ohne Land läuft nichts davon.
mod ahead;
mod crew;
mod dug;
mod hands;
mod look;
mod pack;
mod plants;
mod rock;
mod sight;
mod slots;
mod stream;

pub(crate) use look::LandGpu;
pub use look::{GroundLook, LandLook, TurfLook};
pub use plants::Shown;
pub use stream::LandStream;

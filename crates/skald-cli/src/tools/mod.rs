//! Werkzeuge ohne laufenden Dev-Modus: prüfen, testen, Bilder vergleichen, ausliefern, nachschlagen.
mod build;
mod check;
mod compare;
mod docs;
pub mod pack;
mod speech;
pub mod test;

pub use build::{Opts as BuildOpts, build};
pub use check::check;
pub use compare::compare;
pub use docs::{DOCS, docs};
pub use speech::{VoiceOpts, lips, voice};
pub use test::{bot_scene, test};

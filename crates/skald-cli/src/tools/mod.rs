//! Werkzeuge ohne laufenden Dev-Modus: prüfen, testen, Bilder vergleichen, ausliefern, nachschlagen.
pub mod balance;
mod build;
pub mod car;
mod check;
mod compare;
mod crew;
mod docs;
mod example;
pub mod listen;
pub mod material;
pub mod motions;
pub mod pack;
pub mod playtest;
pub mod recipe;
pub mod scene;
mod speech;
pub mod test;
pub mod text;
pub mod track;

pub use build::{Opts as BuildOpts, build};
pub use check::{check, long_files};
pub use compare::compare;
pub use docs::{DOCS, docs};
pub use example::example;
pub use listen::{Listen, listen};
pub use speech::{VoiceOpts, lips, voice};
pub use test::{TestOpts, bot_scene, test};

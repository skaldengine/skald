//! Werkzeuge ohne laufenden Dev-Modus: prüfen, testen, Bilder vergleichen, ausliefern, nachschlagen.
mod build;
mod check;
mod compare;
mod docs;
pub mod motions;
pub mod pack;
pub mod recipe;
pub mod scene;
pub mod test;

pub use build::{Opts as BuildOpts, build};
pub use check::{check, long_files};
pub use compare::compare;
pub use docs::{DOCS, docs};
pub use test::{bot_scene, test};

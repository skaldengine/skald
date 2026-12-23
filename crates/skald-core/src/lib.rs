//! Spielkern von Skald: Dateien, Szenen, Figuren, Physik, Skripte, Ton. Läuft auch ganz ohne Fenster und Grafikkarte.
pub mod acoustics;
pub mod ai;
#[cfg(test)]
extern crate self as skald_core;

pub mod anim;
pub mod assets;
pub mod audio;
pub mod basin;
pub mod face;
pub mod fx;
pub mod phys;
pub mod save;
pub mod script;
pub mod tick;
pub mod traverse;
pub mod weather;
pub mod world;

/// Szenen als Text, in einem eigenen Crate
pub use skald_scene as scene;
/// Schrift, Texte, Gespräche, Eingaben und Einstellungen stehen in einem eigenen Crate
pub use skald_ui::{input, settings, story, text, texts, ui, words};

/// Dateien lesen, lose oder aus den Paketen eines fertigen Spiels
pub use skald_files as files;

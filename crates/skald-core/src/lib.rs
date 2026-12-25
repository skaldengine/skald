//! Spielkern von Skald: Dateien, Szenen, Figuren, Physik, Skripte, Ton. Läuft auch ganz ohne Fenster und Grafikkarte.
pub mod acoustics;
pub mod ai;
#[cfg(test)]
extern crate self as skald_core;

pub mod anim;
pub mod apace;
pub mod assets;
pub mod audio;
pub mod basin;
pub mod cars;
pub mod chart;
pub mod effects;
pub mod face;
pub mod flat;
pub mod fx;
pub mod land;
pub mod net;
pub mod phys;
pub mod reel;
pub mod save;
pub mod script;
pub mod sim;
pub mod soft;
pub mod tally;
pub mod tick;
pub mod traverse;
pub mod weather;
pub mod world;

/// Dateien lesen, lose oder aus den Paketen eines fertigen Spiels
pub use skald_files as files;
/// Szenen als Text
pub use skald_scene as scene;
/// Schrift, Texte, Gespräche, Eingaben und Einstellungen
pub use skald_ui::{input, settings, story, text, texts, ui, words};

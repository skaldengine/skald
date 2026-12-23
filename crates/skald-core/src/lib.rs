//! Spielkern von Skald: Dateien, Szenen, Figuren, Physik, Skripte, Ton. Läuft auch ganz ohne Fenster und Grafikkarte.
pub mod acoustics;
pub mod ai;
#[cfg(test)]
extern crate self as skald_core;

pub mod anim;
pub mod assets;
pub mod audio;
pub mod basin;
pub mod effects;
pub mod face;
pub mod fx;
pub mod input;
pub mod phys;
pub mod reel;
pub mod save;
pub mod scene;
pub mod script;
pub mod settings;
pub mod story;
pub mod text;
pub mod texts;
pub mod tick;
pub mod traverse;
pub mod ui;
pub mod weather;
pub mod words;
pub mod world;

/// Dateien lesen, lose oder aus den Paketen eines fertigen Spiels
pub use skald_files as files;

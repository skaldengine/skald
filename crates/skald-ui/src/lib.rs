//! Was ein Spiel mit dem Menschen davor spricht: Ordner des Spiels, Schrift und Zeichen, Texte und Sprachen, Gespräche
//! und Aufgaben, Eingaben, Einstellungen. Kennt weder Welt noch Physik noch Skripte. Von außen heißen die Teile
//! `skald_core::text`, `skald_core::input` und so weiter.
mod build_info;
mod folder;
mod game_info;
pub mod input;
mod save_info;
pub mod settings;
pub mod story;
pub mod text;
pub mod texts;
pub mod ui;
mod unsaved;
pub mod words;

pub use build_info::{BuildInfo, Edge, MaxSize, Split};
pub use folder::Folder;
pub use game_info::{GameInfo, Load};
pub use save_info::{Remember, SaveInfo};
pub use unsaved::Unsaved;

pub(crate) use skald_files as files;

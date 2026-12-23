//! Der Editor von Skald: eigenes Fenster, das Spiel in voller Grafik in der Mitte, Bereiche darum.
//! Er schreibt dieselben Textdateien wie jeder andere. Anleitung für neue Bereiche: docs/en/editor.md
pub mod action;
pub mod asset;
mod commands;
pub mod docs;
pub mod editor;
mod edits;
pub mod files;
pub mod fuzzy;
pub mod keys;
pub mod log;
pub mod paint;
pub mod panel;
pub mod play;
pub mod pose;
pub mod prefs;
pub mod prompt;
mod scenes;
pub mod select;
pub mod shell;
pub mod sync;
pub mod theme;
pub mod toast;
pub mod viewport;

pub use action::Action;
pub use editor::{Ask, Cx, Editor, Live};
pub use egui;
pub use egui_winit;
pub use skald_edit;
pub use panel::{Home, Panel, PanelInfo};
pub use shell::Shell;

//! Einstellungen des Benutzers in cache/editor/prefs.toml.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Prefs {
    /// Vergrößerung der Oberfläche, zusätzlich zur Einstellung des Systems
    pub zoom: f32,
    /// Auch ohne Änderung laufend zeichnen: Wind, Wasser und Rauch bewegen sich beim Bearbeiten
    #[serde(rename = "always_live")]
    pub realtime: bool,
    /// Bilder je Sekunde beim Bearbeiten
    pub fps: u32,
    /// Meter je Sekunde beim Fliegen
    pub fly_speed: f32,
    /// Grad je Pixel
    pub turn: f32,
    pub invert_y: bool,
    /// Raster beim Bewegen, Drehen, Vergrößern
    pub snap_move: f32,
    pub snap_turn: f32,
    pub snap_scale: f32,
    pub snap: bool,
    /// An den Seiten und Mitten der Nachbarn einrasten
    pub snap_sides: bool,
    /// Zusammen spielen: wie viele, an welcher Leitung, und was die anderen tun, siehe [`crate::together`]
    pub players: usize,
    pub line: String,
    pub others: String,
    pub play_tick_none: bool,
    pub play_keep: bool,
    pub play_shortcuts: bool,
    pub game_size: [u32; 2],
    pub game_own: [u32; 2],
    /// Sekunden zwischen zwei Sicherungen
    pub autosave: f32,
    /// Programm für Textdateien, `{file}` und `{line}` werden ersetzt
    pub opener: String,
    #[serde(skip)]
    file: PathBuf,
    #[serde(skip)]
    stored: String,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            realtime: false,
            fps: 60,
            fly_speed: 6.0,
            turn: 0.16,
            invert_y: false,
            snap_move: 0.25,
            snap_turn: 15.0,
            snap_scale: 0.1,
            snap: true,
            snap_sides: false,
            players: 1,
            line: crate::together::LINES[1].1.into(),
            others: crate::together::STILL.into(),
            play_tick_none: false,
            play_keep: false,
            play_shortcuts: false,
            game_size: [0; 2],
            game_own: [1600, 1000],
            autosave: 20.0,
            opener: "code --goto {file}:{line}".into(),
            file: PathBuf::new(),
            stored: String::new(),
        }
    }
}
impl Prefs {
    pub fn load(file: PathBuf) -> Self {
        let (own, stored): (Self, String) = crate::files::read_toml(&file);
        Self { file, stored, ..own }
    }
    /// Nur wenn sich etwas geändert hat
    pub fn save(&mut self) {
        let text = toml::to_string(self).unwrap_or_default();
        if text != self.stored {
            if let Err(e) = crate::files::write(&self.file, text.as_bytes()) {
                log::warn!("The settings could not be saved: {e:#}");
            }
            self.stored = text;
        }
    }
}

//! Speichern. Was in der Welt anders ist als in der Szenendatei, merkt sich die Engine selbst (`thing`, `world`), es
//! kommt zu dem, was Skripte in `store` ablegen. Ein Spielstand ist eine Datei mit Prüfsumme (`slots`).
mod slots;
mod thing;
mod world;

pub use slots::{Head, Saves};
pub use thing::Thing;
pub use world::{Memory, key, key_at};

use serde::Deserialize;

/// `[save]` in `game.toml`
#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct SaveInfo {
    /// Fassung der Spielstände. Ältere hebt `scripts/migrate.luau` an
    pub version: u32,
    /// Plätze, aus denen der Spieler wählt
    pub slots: u32,
    /// Automatische Spielstände, die sich abwechseln
    pub autos: u32,
    /// Was beim Verlassen nicht vergessen wird
    pub remember: Remember,
}
#[derive(Clone, Copy, Deserialize, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Remember {
    /// Szenen und Zonen beginnen immer neu
    #[default]
    None,
    /// Zonen behalten, was in ihnen geschah
    Zones,
    /// Szenen auch
    All,
}
impl Default for SaveInfo {
    fn default() -> Self {
        Self { version: 1, slots: 10, autos: 3, remember: Remember::None }
    }
}

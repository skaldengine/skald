//! Speichern. Was in der Welt anders ist als in der Szenendatei, merkt sich die Engine selbst (`thing`, `world`), es
//! kommt zu dem, was Skripte in `store` ablegen. Ein Spielstand ist eine Datei mit Prüfsumme (`slots`).
mod back;
mod body;
mod broken;
mod fresh;
mod here;
mod plain;
mod slots;
mod thing;
mod world;

pub(crate) use plain::{bytes, text};
pub use skald_ui::{Remember, SaveInfo};
pub use slots::{Head, Saves};
pub use thing::Thing;
pub use world::{Memory, key, key_at, tell_apart};

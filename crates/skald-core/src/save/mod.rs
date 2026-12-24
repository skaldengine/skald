//! Speichern. Was in der Welt anders ist als in der Szenendatei, merkt sich die Engine selbst (`thing`, `world`), es
//! kommt zu dem, was Skripte in `store` ablegen. Ein Spielstand ist eine Datei mit Prüfsumme (`slots`).
mod back;
mod body;
mod broken;
mod effect;
mod flat;
mod fresh;
mod here;
mod line;
mod look;
mod plain;
mod room;
mod slots;
mod thing;
mod tune;
mod world;

pub(crate) use plain::{bytes, text};
pub use skald_ui::{Remember, SaveInfo};
pub use slots::{Head, Saves};
pub use thing::Thing;
pub use world::{Memory, key, key_at, tell_apart};

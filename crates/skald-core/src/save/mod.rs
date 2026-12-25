//! Speichern. Was in der Welt anders ist als in der Szenendatei, merkt sich die Engine selbst (`thing`, `world`), es
//! kommt zu dem, was Skripte in `store` ablegen. Ein Spielstand ist eine Datei mit Prüfsumme (`slots`).
mod back;
mod body;
mod broken;
mod burnt;
mod effect;
mod file;
mod flat;
mod fresh;
mod hang;
mod here;
mod key;
mod line;
mod look;
mod plain;
mod profile;
mod room;
mod seam;
mod shot;
mod slots;
mod thing;
mod tune;
mod world;

pub use file::Head;
pub(crate) use file::{Slot, backup, pack, pack_raw, read, unpack, write};
pub(crate) use hang::is_sound;
pub use key::{key, key_at, tell_apart};
pub(crate) use plain::{bytes, text};
pub(crate) use shot::{Album, Shot};
pub use skald_ui::{Remember, SaveInfo};
pub use slots::Saves;
pub use thing::Thing;
pub use world::Memory;

//! Luau-Schnittstelle: Was Skripte sehen und tun können. Jede Datei hier ist ein Thema (`cam` steht in `camera`,
//! `fx` in `effects` …), die Liste darunter meldet sie alle an. Komplette Beschreibung in docs/en/scripting.md.
mod access;
mod beast;
mod bot;
mod camera;
mod character;
mod code;
mod effects;
mod entity;
mod env;
mod error;
mod events;
mod files;
mod game;
mod input;
mod motion;
mod print;
mod rewind;
mod settings;
mod sound;
mod store;
mod time;
mod traverse;
mod ui;
mod vm;
mod weather;
mod world;

pub use access::V3;
pub use entity::Ent;
pub use files::STD;
pub use game::Game;
pub use vm::{Script, compile};
pub use weather::readings;

use mlua::Lua;

type R<T> = mlua::Result<T>;

/// Was ein Skript an Namen vorfindet. `require` und `data` kommen mit dem Spielordner aus `files` dazu.
const TOPICS: [fn(&Lua) -> R<()>; 11] = [
    entity::register,
    world::register,
    camera::register,
    input::register,
    time::register,
    sound::register,
    ui::register,
    effects::register,
    store::register,
    settings::register,
    print::register,
];

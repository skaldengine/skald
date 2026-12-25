//! Luau-Schnittstelle: Was Skripte sehen und tun können. Jede Datei hier ist ein Thema (`cam` steht in `camera`,
//! `fx` in `effects` …), die Liste darunter meldet sie alle an. Komplette Beschreibung in docs/en/scripting.md.
mod access;
mod act;
mod beast;
mod boot;
mod bot;
mod camera;
mod car;
mod character;
mod chart;
mod checks;
mod clips;
mod code;
mod component;
mod cover;
mod decals;
mod dig;
mod effects;
mod entity;
mod env;
mod error;
mod events;
mod face;
mod fault;
mod files;
mod fire;
mod flat;
mod flat_map;
mod flat_puppet;
mod flat_thing;
mod flight;
mod game;
mod guide;
mod held;
mod input;
mod kit;
mod lamp;
mod land;
mod mind;
mod motion;
mod nav;
mod net;
mod network;
mod next;
mod object;
mod parts;
mod physics;
mod print;
mod probe;
mod require;
mod rewind;
mod roll;
mod save;
mod seek;
mod settings;
mod shade;
mod shoot;
mod sim;
mod sim_ask;
mod sim_build;
mod sim_bulk;
mod sim_factory;
mod sim_net;
mod sim_plan;
mod sound;
mod stir;
mod store;
mod story;
mod strain;
mod tape;
mod time;
mod traffic;
mod traverse;
mod types;
mod ui;
mod ui_kit;
mod ui_lines;
mod ui_shader;
mod vm;
mod watch;
mod water;
mod weather;
mod world;

pub use access::V3;
pub use checks::{Findings, check_of};
pub use entity::Ent;
pub use files::all_std;
pub use game::Game;
pub use net::SharedNet;
pub use object::{Found, declared, gather};
pub use require::aliases;
pub use types::{template, types};
pub use vm::{Script, compile, syntax};
pub use watch::Hot;
pub use weather::readings;

use mlua::Lua;

type R<T> = mlua::Result<T>;

/// Was ein Skript an Namen vorfindet. `require` und `data` kommen mit dem Spielordner aus `require` dazu.
const TOPICS: [fn(&Lua) -> R<()>; 19] = [
    entity::register,
    world::register,
    camera::register,
    flat::register,
    input::register,
    time::register,
    sound::register,
    ui::register,
    effects::register,
    store::register,
    settings::register,
    story::register,
    save::register,
    chart::register,
    print::register,
    nav::register,
    tape::register,
    sim::register,
    net::register,
];

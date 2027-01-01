mod absent;
mod access;
mod act;
mod beast;
mod boot;
mod bot;
mod camera;
mod car;
mod change;
mod character;
mod chart;
mod checks;
mod clips;
mod code;
mod component;
mod cover;
#[cfg(feature = "debug")]
pub mod debug;
#[cfg(not(feature = "debug"))]
#[path = "nodebug.rs"]
mod debug;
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
#[cfg(not(target_family = "wasm"))]
mod hot;
mod input;
mod kit;
mod lamp;
mod land;
mod mind;
mod mist;
mod motion;
mod nav;
mod net;
mod network;
mod next;
mod object;
mod parts;
mod physics;
mod presses;
mod print;
mod probe;
mod quick;
mod require;
mod rewind;
mod roll;
#[cfg(feature = "debug")]
mod roster;
mod save;
mod search;
mod seek;
mod settings;
mod shade;
mod shoot;
mod shown;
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
mod video;
mod vm;
mod watch;
mod water;
mod weather;
mod world;

pub use access::V3;
pub use checks::{Findings, check_of};
pub use component::Told;
pub use entity::Ent;
pub use files::all_std;
pub use game::Game;
pub use net::SharedNet;
pub use object::{Found, declared, gather};
pub use presses::{Press, end_presses, watch_presses};
pub use require::aliases;
pub use rewind::TooLong;
pub use search::{Search, listen, searched};
pub use types::{library, modules, plugin, type_of_component, types};
pub use vm::{Script, compile, syntax};
pub use watch::Hot;
pub use weather::readings;

use mlua::Lua;

type R<T> = mlua::Result<T>;

const TOPICS: [fn(&Lua) -> R<()>; 20] = [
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
    shown::register,
    chart::register,
    print::register,
    if crate::FLAT { absent::topics } else { nav::register },
    tape::register,
    if crate::FLAT { absent::topics } else { sim::register },
    net::register,
];

//! Ein Spiel ohne Bild und Ton für andere offen halten, dazu der Vermittler und die Liste offener Spiele. Kennt weder
//! Fenster noch Grafikkarte. `skald` benutzt es für `skald host`, das Programm `skald-server` ist nichts als das.
mod finished;
mod host;
pub mod kit;
mod list;
mod reach;
mod relay;
mod settings;
mod signal;
pub mod words;

pub use finished::{finished, open_finished, program};
pub use host::{Opts, key, open, run};
pub use list::{Opts as ListOpts, run as list};
pub use reach::{invitation, place};
pub use relay::{Opts as RelayOpts, run as relay};

/// Steht so in jedem fertigen Serverprogramm. `skald build --server` erkennt daran, ob es zu dieser Engine passt
pub const MARK: &str = concat!("skald-server version ", env!("CARGO_PKG_VERSION"), " for skald");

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

pub const MARK: &str = concat!("skald-server version ", env!("CARGO_PKG_VERSION"), " for skald");

//! Zusammen spielen auf der Kommandozeile: Server ohne Bild, Verzeichnis und Probeläufe an einer schlechten Leitung.
//! Was davon auch ohne diese Engine auf einem gemieteten Rechner läuft, steht in `skald-server`.
mod find;
mod line;
mod serve;
mod sim;
mod token;

pub use line::Weather;
pub use serve::{Directory, Host, directory, host, relay};

use anyhow::Result;
use skald_core::files::Workspace;
use skald_server::open;

#[derive(clap::Subcommand)]
pub enum Cmd {
    /// A server and players in one process over a simulated bad line, faster than real time and the same every time
    Sim(sim::Opts),
    /// The connection of the running dev mode: ping, loss, bytes, corrections
    Stats,
    /// Look for open games in the local network and in the directory named in net.toml
    Find {
        /// Seconds to wait for answers
        #[arg(long, default_value_t = 3.0)]
        seconds: f32,
    },
    /// Run a relay: it brings players together whose routers let nobody in, for rooms with a code instead of an address
    Relay(serve::Relay),
    /// Hand out a ticket for a server that was started with --tokens
    Token(token::Opts),
}
pub fn run(root: &Workspace, game: &str, c: Cmd) -> Result<()> {
    match c {
        Cmd::Sim(o) => sim::run(root, game, &o),
        Cmd::Stats => crate::client::call(root, Some(game), &["net".into()]),
        Cmd::Find { seconds } => find::find(root, game, seconds),
        Cmd::Token(o) => token::run(&o),
        Cmd::Relay(o) => relay(&o),
    }
}

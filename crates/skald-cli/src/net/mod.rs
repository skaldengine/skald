//! Zusammen spielen auf der Kommandozeile: Server ohne Bild, Verzeichnis und Probeläufe an einer schlechten Leitung.
#[cfg(feature = "dev")]
mod directory;
#[cfg(feature = "dev")]
mod find;
mod host;
#[cfg(feature = "dev")]
mod line;
#[cfg(feature = "dev")]
mod relay;
mod signal;
#[cfg(feature = "dev")]
mod sim;
#[cfg(feature = "dev")]
mod token;

#[cfg(feature = "dev")]
pub use directory::Opts as DirectoryOpts;
pub use host::Opts as HostOpts;
#[cfg(feature = "dev")]
pub use line::Weather;

use anyhow::{Result, ensure};
use skald_core::assets::Assets;
use skald_core::files::Workspace;

#[cfg(feature = "dev")]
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
    Relay(relay::Opts),
    /// Hand out a ticket for a server that was started with --tokens
    Token(token::Opts),
}
#[cfg(feature = "dev")]
pub fn run(root: &Workspace, game: &str, c: Cmd) -> Result<()> {
    match c {
        Cmd::Sim(o) => sim::run(root, game, &o),
        Cmd::Stats => crate::client::call(root, Some(game), &["net".into()]),
        Cmd::Find { seconds } => find::find(root, game, seconds),
        Cmd::Token(o) => token::run(&o),
        Cmd::Relay(o) => relay::run(&o),
    }
}
pub fn host(root: &Workspace, game: &str, o: &HostOpts) -> Result<()> {
    host::run(root, game, o)
}
#[cfg(feature = "dev")]
pub use relay::run as relay;
#[cfg(feature = "dev")]
pub fn directory(o: &DirectoryOpts) -> Result<()> {
    directory::run(o)
}
/// Ein Spiel ohne Grafikkarte
fn open(root: &Workspace, game: &str) -> Result<Assets> {
    let mut a = Assets::open(root, game)?;
    ensure!(
        skald_core::files::exists(a.game.join("net.toml")),
        "'{game}' has no net.toml, so there is nothing to play together. See: skald docs networking"
    );
    let m = a.all_models()?;
    a.ready_unseen(&m)?;
    a.load_infos(&m)?;
    // Jeder Lauf für sich, nicht mit den Spielständen von jemandem
    a.saves = Default::default();
    Ok(a)
}

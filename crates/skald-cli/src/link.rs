//! `--host` und `--join`: das Spiel im Fenster gleich mit anderen verbinden.
use anyhow::{Context, Result};
use skald_core::{
    net::{HostOpts, JoinOpts, Net},
    script::Game,
};
use skald_net::directory;
use std::net::{SocketAddr, ToSocketAddrs};

#[derive(clap::Args, Clone, Debug, Default, PartialEq)]
pub struct Link {
    /// Join a game: address, address:port or an invitation
    #[arg(long, value_name = "ADDRESS", conflicts_with = "host")]
    pub join: Option<String>,
    /// Only watch the game to join
    #[arg(long, requires = "join")]
    pub watch: bool,
    /// Do not go on as the server if the host of the game to join leaves
    #[arg(long, requires = "join")]
    pub no_take_over: bool,
    /// Others can join this game
    #[arg(long)]
    pub host: bool,
    /// Name of the player
    #[arg(long, value_name = "NAME", default_value = "")]
    pub name: String,
    /// Password of the game to join or to host
    #[arg(long, value_name = "TEXT", default_value = "")]
    pub password: String,
    /// Ticket from 'skald net token'
    #[arg(long, value_name = "TEXT", default_value = "")]
    pub token: String,
    /// UDP port for --host, default is the one in net.toml
    #[arg(long)]
    pub port: Option<u16>,
    /// Speak only with programs on this computer
    #[arg(long)]
    pub local: bool,
    /// With --host: open a room at the relay, others join with its code instead of an address
    #[arg(long, requires = "host")]
    pub room: bool,
    /// Relay for the room to open or to join, default is the one in net.toml
    #[arg(long, value_name = "ADDRESS")]
    pub relay: Option<String>,
    /// In a room: tell nobody the address of this computer, everything goes through the relay
    #[arg(long)]
    pub relay_only: bool,
    /// With --host: keep the world and everybody in it under this name, and go on in it next time
    #[arg(long, value_name = "NAME", requires = "host")]
    pub world: Option<String>,
}
impl Link {
    /// Gleich nach dem Laden, vor dem ersten Bild
    pub fn apply(&self, g: &Game) -> Result<()> {
        if self.join.is_none() && !self.host {
            return Ok(());
        }
        let n = g.net.as_ref().context("--host and --join need a net.toml in the game: skald docs networking")?;
        let mut n = n.borrow_mut();
        if let Some(to) = &self.join {
            let o = JoinOpts {
                name: self.name.clone(),
                password: self.password.clone(),
                token: self.token.clone(),
                watch: self.watch,
                declines: self.no_take_over,
                relay: self.relay.clone(),
                direct: self.relay_only.then_some(false),
                line: None,
            };
            n.join(to, o)?;
            log::info!("Joining {to} …");
            return Ok(());
        }
        let base = HostOpts::default();
        n.host(HostOpts {
            password: self.password.clone(),
            port: self.port,
            local: self.local || base.local,
            player: Some(self.name.clone()),
            room: self.room,
            relay: self.relay.clone(),
            direct: self.relay_only.then_some(false),
            world: self.world.clone(),
            ..base
        })?;
        n.begin_world(&mut g.world.borrow_mut());
        log::info!("Open for others. Invitation: {}", invitation(&mut n, self.local));
        Ok(())
    }
}
/// Text zum Verschicken
pub fn invitation(n: &mut Net, local: bool) -> String {
    let t = n.invite().unwrap_or_default();
    match t.split_once(':') {
        Some((_, rest)) if local && !t.contains('@') => format!("127.0.0.1:{rest}"),
        _ => t,
    }
}
/// Adresse eines Verzeichnisses
pub fn place(d: &str) -> Option<SocketAddr> {
    let full = if d.contains(':') { d.to_string() } else { format!("{d}:{}", directory::PORT) };
    full.to_socket_addrs().ok()?.find(SocketAddr::is_ipv4)
}

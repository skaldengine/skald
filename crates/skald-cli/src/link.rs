use anyhow::{Context, Result};
use skald_core::{
    net::{HostOpts, JoinOpts},
    script::Game,
};
use skald_server::invitation;

#[derive(clap::Args, Clone, Debug, Default, PartialEq)]
pub struct Link {
    #[arg(
        long,
        value_name = "ADDRESS",
        conflicts_with = "host",
        help = "Join a game: address, address:port or an invitation"
    )]
    pub join: Option<String>,
    #[arg(long, requires = "join", help = "Only watch the game to join")]
    pub watch: bool,
    #[arg(long, requires = "join", help = "Do not go on as the server if the host of the game to join leaves")]
    pub no_take_over: bool,
    #[arg(long, help = "Others can join this game")]
    pub host: bool,
    #[arg(long, value_name = "NAME", default_value = "", help = "Name of the player")]
    pub name: String,
    #[arg(long, value_name = "TEXT", default_value = "", help = "Password of the game to join or to host")]
    pub password: String,
    #[arg(long, value_name = "TEXT", default_value = "", help = "Ticket from 'skald net token'")]
    pub token: String,
    #[arg(long, help = "UDP port for --host, default is the one in net.toml")]
    pub port: Option<u16>,
    #[arg(long, help = "Speak only with programs on this computer")]
    pub local: bool,
    #[arg(
        long,
        requires = "host",
        help = "With --host: open a room at the relay, others join with its code instead of an address"
    )]
    pub room: bool,
    #[arg(
        long,
        value_name = "ADDRESS",
        help = "Relay for the room to open or to join, default is the one in net.toml"
    )]
    pub relay: Option<String>,
    #[arg(long, help = "In a room: tell nobody the address of this computer, everything goes through the relay")]
    pub relay_only: bool,
    #[arg(
        long,
        value_name = "NAME",
        requires = "host",
        help = "With --host: keep the world and everybody in it under this name, and go on in it next time"
    )]
    pub world: Option<String>,
}
impl Link {
    pub fn apply(&self, g: &Game) -> Result<()> {
        if self.join.is_none() && !self.host {
            return Ok(());
        }
        let n = g.net.as_ref().context("--host and --join need a net.toml in the game: skald docs networking")?;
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
            n.borrow_mut().join(to, o)?;
            log::info!("Joining {to} …");
            return Ok(());
        }
        let base = HostOpts::default();
        let o = HostOpts {
            password: self.password.clone(),
            port: self.port,
            local: self.local || base.local,
            player: Some(self.name.clone()),
            room: self.room,
            relay: self.relay.clone(),
            direct: self.relay_only.then_some(false),
            ..base
        };
        g.host(o, self.world.as_deref())?;
        log::info!("Open for others. Invitation: {}", invitation(&mut n.borrow_mut(), self.local));
        Ok(())
    }
}

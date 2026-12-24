//! Die Kommandozeile für das, was `skald-server` tut: ein Spiel offen halten, Räume vermitteln, Spiele auflisten.
use anyhow::Result;
use skald_core::files::Workspace;
use skald_net::{directory, relay};
use skald_server::{ListOpts, Opts, RelayOpts};
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Host {
    /// Scene, default is the start scene of the game. A world from --world goes on where it was
    #[arg(long)]
    scene: Option<String>,
    /// UDP port, default is the one in net.toml
    #[arg(long)]
    port: Option<u16>,
    /// Most players, default is the number in net.toml
    #[arg(long)]
    players: Option<usize>,
    /// Name in the lists of open games
    #[arg(long, default_value = "")]
    name: String,
    /// Text about the game for those who look for one, up to 128 bytes
    #[arg(long, value_name = "TEXT", default_value = "")]
    tags: String,
    #[arg(long, default_value = "")]
    password: String,
    /// File with a key: only players with a ticket from 'skald net token' may join
    #[arg(long, value_name = "FILE")]
    tokens: Option<PathBuf>,
    /// List the game in this directory, default is the one in net.toml
    #[arg(long, value_name = "ADDRESS")]
    directory: Option<String>,
    /// Open a room at the relay: others join with its code, and no router has to let anybody in
    #[arg(long)]
    room: bool,
    /// Relay for the room, default is the one in net.toml
    #[arg(long, value_name = "ADDRESS", requires = "room")]
    relay: Option<String>,
    /// Tell nobody in the room the address of this computer, everything goes through the relay
    #[arg(long, requires = "room")]
    relay_only: bool,
    /// Only for programs on this computer
    #[arg(long)]
    local: bool,
    /// Keep 'store' of the scripts in this file, so that it is still there after a restart
    #[arg(long, value_name = "FILE")]
    keep: Option<PathBuf>,
    /// Keep the whole world and everybody who was ever in it in this folder: 'skald docs worlds'
    #[arg(long, value_name = "FOLDER", conflicts_with = "keep")]
    world: Option<PathBuf>,
    /// Stop after this many seconds
    #[arg(long)]
    seconds: Option<f32>,
}
pub fn host(root: &Workspace, game: &str, o: Host) -> Result<()> {
    let all = Opts {
        scene: o.scene,
        port: o.port,
        players: o.players,
        name: o.name,
        tags: o.tags,
        password: o.password,
        tokens: o.tokens,
        directory: o.directory,
        room: o.room,
        relay: o.relay,
        relay_only: o.relay_only,
        local: o.local,
        keep: o.keep,
        world: o.world,
        seconds: o.seconds,
    };
    skald_server::run(root, game, &all)
}
#[derive(clap::Args)]
pub struct Relay {
    #[arg(long, default_value_t = relay::PORT)]
    port: u16,
    /// Most rooms at a time
    #[arg(long, default_value_t = 1000)]
    rooms: usize,
    /// Most kB per second through one room. A direct way between two players costs the relay nothing
    #[arg(long, value_name = "KB", default_value_t = 1500.0)]
    room_rate: f64,
    /// Most kB per second in total
    #[arg(long, value_name = "KB", default_value_t = 12_000.0)]
    rate: f64,
    /// Only for programs on this computer
    #[arg(long)]
    local: bool,
    /// Stop after this many seconds
    #[arg(long)]
    seconds: Option<f32>,
}
pub fn relay(o: &Relay) -> Result<()> {
    let Relay { port, rooms, room_rate, rate, local, seconds } = *o;
    skald_server::relay(&RelayOpts { port, rooms, room_rate, rate, local, seconds })
}
#[derive(clap::Args)]
pub struct Directory {
    /// UDP port for the games
    #[arg(long, default_value_t = directory::PORT)]
    port: u16,
    /// Also show the list to browsers, on this TCP port or at an address such as 127.0.0.1:8080
    #[arg(long, value_name = "PORT")]
    web: Option<String>,
    /// Headline of that page
    #[arg(long, default_value = "Open games")]
    title: String,
    /// List only this game: the name of its folder, and what the page calls it. May come several times
    #[arg(long, value_name = "NAME=TITLE")]
    only: Vec<String>,
    /// Only for programs on this computer
    #[arg(long)]
    local: bool,
    /// Stop after this many seconds
    #[arg(long)]
    seconds: Option<f32>,
}
pub fn directory(o: &Directory) -> Result<()> {
    skald_server::list(&ListOpts {
        port: o.port,
        web: o.web.clone(),
        games: o.only.clone(),
        title: o.title.clone(),
        local: o.local,
        seconds: o.seconds,
    })
}

use anyhow::Result;
use skald_core::files::Workspace;
use skald_net::{directory, relay};
use skald_server::{ListOpts, Opts, RelayOpts};
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Host {
    #[arg(long, help = "Scene, default is the start scene of the game. A world from --world goes on where it was")]
    scene: Option<String>,
    #[arg(long, help = "UDP port, default is the one in net.toml")]
    port: Option<u16>,
    #[arg(long, help = "Most players, default is the number in net.toml")]
    players: Option<usize>,
    #[arg(long, default_value = "", help = "Name in the lists of open games")]
    name: String,
    #[arg(
        long,
        value_name = "TEXT",
        default_value = "",
        help = "Text about the game for those who look for one, up to 128 bytes"
    )]
    tags: String,
    #[arg(long, default_value = "")]
    password: String,
    #[arg(
        long,
        value_name = "FILE",
        help = "File with a key: only players with a ticket from 'skald net token' may join"
    )]
    tokens: Option<PathBuf>,
    #[arg(long, value_name = "ADDRESS", help = "List the game in this directory, default is the one in net.toml")]
    directory: Option<String>,
    #[arg(long, help = "Open a room at the relay: others join with its code, and no router has to let anybody in")]
    room: bool,
    #[arg(
        long,
        value_name = "ADDRESS",
        requires = "room",
        help = "Relay for the room, default is the one in net.toml"
    )]
    relay: Option<String>,
    #[arg(
        long,
        requires = "room",
        help = "Tell nobody in the room the address of this computer, everything goes through the relay"
    )]
    relay_only: bool,
    #[arg(long, help = "Only for programs on this computer")]
    local: bool,
    #[arg(
        long,
        value_name = "FILE",
        help = "Keep 'store' of the scripts in this file, so that it is still there after a restart"
    )]
    keep: Option<PathBuf>,
    #[arg(
        long,
        value_name = "FOLDER",
        conflicts_with = "keep",
        help = "Keep the whole world and everybody who was ever in it in this folder: 'skald docs worlds'"
    )]
    world: Option<PathBuf>,
    #[arg(long, help = "Stop after this many seconds")]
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
    #[arg(long, default_value_t = 1000, help = "Most rooms at a time")]
    rooms: usize,
    #[arg(
        long,
        value_name = "KB",
        default_value_t = 1500.0,
        help = "Most kB per second through one room. A direct way between two players costs the relay nothing"
    )]
    room_rate: f64,
    #[arg(long, value_name = "KB", default_value_t = 12_000.0, help = "Most kB per second in total")]
    rate: f64,
    #[arg(long, help = "Only for programs on this computer")]
    local: bool,
    #[arg(long, help = "Stop after this many seconds")]
    seconds: Option<f32>,
}
pub fn relay(o: &Relay) -> Result<()> {
    let Relay { port, rooms, room_rate, rate, local, seconds } = *o;
    skald_server::relay(&RelayOpts { port, rooms, room_rate, rate, local, seconds })
}
#[derive(clap::Args)]
pub struct Directory {
    #[arg(long, default_value_t = directory::PORT, help = "UDP port for the games")]
    port: u16,
    #[arg(
        long,
        value_name = "PORT",
        help = "Also show the list to browsers, on this TCP port or at an address such as 127.0.0.1:8080"
    )]
    web: Option<String>,
    #[arg(long, default_value = "Open games", help = "Headline of that page")]
    title: String,
    #[arg(
        long,
        value_name = "NAME=TITLE",
        help = "List only this game: the name of its folder, and what the page calls it. May come several times"
    )]
    only: Vec<String>,
    #[arg(long, help = "Only for programs on this computer")]
    local: bool,
    #[arg(long, help = "Stop after this many seconds")]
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

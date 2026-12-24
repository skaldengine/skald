//! `skald net sim`: wie sich ein Spiel an einer schlechten Leitung anfühlt, in Zahlen.
use super::Weather;
use crate::tools::test::{bot_scene, scene as scene_of};
use anyhow::{Context, Result, ensure};
use skald_core::files::Workspace;
use skald_core::net::{Party, PartyOpts};
use std::time::Instant;

#[derive(clap::Args)]
pub struct Opts {
    #[command(flatten)]
    line: Weather,
    /// Scene, default is the one of the bot or the start scene of the game
    #[arg(long)]
    scene: Option<String>,
    /// Bot from bots/ that plays for everybody. Default: one that names the scene and has a '-- net:' line
    #[arg(long)]
    bot: Option<String>,
    /// Game time
    #[arg(long, default_value_t = 20.0)]
    seconds: f32,
    /// People who only watch, besides the players
    #[arg(long, default_value_t = 0)]
    watchers: usize,
    /// The server leaves after so many seconds. With hand_over in net.toml a player goes on
    #[arg(long, value_name = "SECONDS")]
    host_leaves: Option<f32>,
    /// Everything goes through a relay, as if no router let anybody in. The way becomes twice as long
    #[arg(long)]
    relay: bool,
}
pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<()> {
    let a = super::open(root, game)?;
    let fits = |b: &String| {
        let src = a.text(&format!("bots/{b}.luau")).unwrap_or_default();
        o.scene.is_none() || scene_of(&src) == o.scene
    };
    let nets = |b: &String| a.text(&format!("bots/{b}.luau")).is_ok_and(|s| s.contains("-- net:"));
    let bot = o.bot.clone().or_else(|| a.list("bots", "luau").into_iter().find(|b| nets(b) && fits(b)));
    let scene = o.scene.clone().or_else(|| bot_scene(root, game, bot.as_deref()?)).unwrap_or(a.info.start.clone());
    let opts = PartyOpts {
        scene: scene.clone(),
        players: o.line.players,
        watchers: o.watchers,
        quality: o.line.quality(),
        seed: o.line.seed,
        bot: bot.clone(),
        relay: o.relay,
        world: None,
    };
    let t = Instant::now();
    let mut p = Party::new(&a, &opts)?;
    let mut leaves = o.host_leaves;
    for _ in 0..(o.seconds.clamp(1.0, 3600.0) * 60.0) as u32 {
        if leaves.take_if(|s| p.seconds() >= *s).is_some() {
            p.host.game.net.iter().for_each(|n| n.borrow_mut().leave());
        }
        p.step(&a)?;
        if let Some(why) = p.lost() {
            anyhow::bail!("after {:.1} s: {why}", p.seconds());
        }
    }
    let mut r = p.report();
    (r["scene"], r["bot"]) = (scene.into(), bot.into());
    r["computed_in_s"] = ((t.elapsed().as_secs_f64() * 10.0).round() / 10.0).into();
    println!("{}", crate::client::pretty(&r));
    ensure!(p.ready(), "not all players came in");
    r.as_object().map(drop).context("report")
}

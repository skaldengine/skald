use super::values;
use crate::{link::Link, tools, window};
use anyhow::{Context, Result};
use skald_core::files::Workspace;
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Play {
    #[command(flatten)]
    win: Win,
    #[arg(long, help = "In the browser, only for 2D games. Loading the page again shows what you changed")]
    web: bool,
    #[arg(
        long,
        value_name = "FOLDER",
        requires = "web",
        help = "With --web: the folder of a player for browsers instead of the one that comes with Skald"
    )]
    program: Option<PathBuf>,
}
pub fn play(root: &Workspace, game: &str, validate: bool, p: Play) -> Result<()> {
    if p.web { tools::play(root, game, p.program.as_deref()) } else { open(root, game, validate, p.win, false) }
}

#[derive(clap::Args)]
pub struct Win {
    #[arg(long, help = "Scene, default is the start scene of the game")]
    pub scene: Option<String>,
    #[arg(long, help = "Full screen instead of a window")]
    pub fullscreen: bool,
    #[arg(long, value_parser = values::size, help = "Size of the picture in pixels [default: 1920x1080]")]
    pub size: Option<[u32; 2]>,
    #[arg(long, help = "Do not bind the frame rate to the screen")]
    pub no_vsync: bool,
    #[arg(long, help = "No sound")]
    pub mute: bool,
    #[arg(
        long,
        value_name = "SECONDS",
        help = "Measure for this many seconds, print frame rate and frame times as JSON, then quit"
    )]
    pub bench: Option<f32>,
    #[arg(
        long,
        value_name = "SECONDS",
        requires = "bench",
        default_value_t = 0.0,
        help = "With --bench: leave out this many seconds at the start"
    )]
    pub after: f32,
    #[arg(
        long,
        value_name = "FILE",
        requires = "bench",
        help = "With --bench: write the times of every frame into this table (CSV)"
    )]
    pub frames: Option<PathBuf>,
    #[arg(long, help = "Let a bot from bots/ play")]
    pub bot: Option<String>,
    #[arg(
        long,
        value_name = "KEY=VALUE",
        help = "One setting of the player, for example graphics.upscaler=fsr. May be repeated. The saved settings are then neither read nor written"
    )]
    pub set: Vec<String>,
    #[command(flatten)]
    pub link: Link,
}

pub fn open(root: &Workspace, game: &str, validate: bool, w: Win, dev: bool) -> Result<()> {
    if let Some(p) = &w.frames {
        std::fs::write(p, "").with_context(|| format!("--frames: could not write {}", p.display()))?;
    }
    window::run(window::Opts {
        root: root.clone(),
        game: game.into(),
        scene: w.scene.or_else(|| tools::bot_scene(root, game, w.bot.as_deref()?)),
        validate,
        mode: if w.fullscreen { Some("borderless") } else { w.size.map(|_| "window") },
        size: w.size.unwrap_or([1920, 1080]),
        vsync: !w.no_vsync,
        save: Some(window::save_path(root, game, dev)).filter(|_| w.bench.is_none()),
        prefs: Some(window::prefs_path(root, game, dev)).filter(|_| w.bench.is_none() && w.set.is_empty()),
        dev,
        mute: w.mute,
        bench: w.bench,
        after: w.after,
        frames: w.frames,
        hitches: true,
        bot: w.bot,
        set: w.set,
        link: w.link,
    })
}

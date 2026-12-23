//! Das Spiel in einem Fenster öffnen: gemeinsame Angaben von `skald play` und `skald dev`.
use super::values;
use crate::{link::Link, tools, window};
use anyhow::Result;
use skald_core::files::Workspace;

#[derive(clap::Args)]
pub struct Win {
    /// Scene, default is the start scene of the game
    #[arg(long)]
    pub scene: Option<String>,
    /// Full screen instead of a window
    #[arg(long)]
    pub fullscreen: bool,
    /// Size of the picture in pixels
    /// [default: 1920x1080]
    #[arg(long, value_parser = values::size)]
    pub size: Option<[u32; 2]>,
    /// Do not bind the frame rate to the screen
    #[arg(long)]
    pub no_vsync: bool,
    /// No sound
    #[arg(long)]
    pub mute: bool,
    /// Measure for this many seconds, print frame rate and frame times as JSON, then quit
    #[arg(long, value_name = "SECONDS")]
    pub bench: Option<f32>,
    /// Let a bot from bots/ play
    #[arg(long)]
    pub bot: Option<String>,
    /// One setting of the player, for example graphics.upscaler=fsr. May be repeated. The saved settings are then
    /// neither read nor written
    #[arg(long, value_name = "KEY=VALUE")]
    pub set: Vec<String>,
    #[command(flatten)]
    pub link: Link,
}

/// Spiel im Fenster, `dev`: mit Nachladen und Befehlen
pub fn open(root: &Workspace, game: &str, validate: bool, w: Win, dev: bool) -> Result<()> {
    window::run(window::Opts {
        root: root.clone(),
        game: game.into(),
        scene: w.scene.or_else(|| tools::bot_scene(root, game, w.bot.as_deref()?)),
        validate,
        mode: if w.fullscreen { Some("borderless") } else { w.size.map(|_| "window") },
        size: w.size.unwrap_or([1920, 1080]),
        vsync: !w.no_vsync,
        // Ein Messlauf fasst den Spielstand nicht an
        save: Some(window::save_path(root, game, dev)).filter(|_| w.bench.is_none()),
        prefs: Some(window::prefs_path(root, game, dev)).filter(|_| w.bench.is_none() && w.set.is_empty()),
        dev,
        mute: w.mute,
        bench: w.bench,
        hitches: true,
        bot: w.bot,
        set: w.set,
        link: w.link,
    })
}

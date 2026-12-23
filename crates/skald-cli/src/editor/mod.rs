//! `skald edit`: verbindet den Editor aus `skald-editor` mit der laufenden Engine, im Fenster oder ohne.
mod app;
mod desk;
mod draw;
mod headless;
mod input;
mod play;
mod rewind;
mod script;
mod snap;
mod sound;
mod studio;
mod together;
mod windows;

use anyhow::Result;
use skald_core::files::Workspace;
use std::path::PathBuf;
use winit::event_loop::{ControlFlow, EventLoop};

#[derive(clap::Args, Clone)]
pub struct Opts {
    /// Scene, default is the one opened last, otherwise the start scene of the game
    #[arg(long)]
    pub scene: Option<String>,
    /// No sound while playing
    #[arg(long)]
    pub mute: bool,
    /// Without a window: run the steps in this JSON file (clicks, drags, keys, checks), then quit
    #[arg(long, value_name = "FILE")]
    pub script: Option<PathBuf>,
    /// Without a window: picture of the whole editor after the steps
    #[arg(long, value_name = "FILE")]
    pub shot: Option<PathBuf>,
    /// Size of the editor without a window
    #[arg(long, default_value = "1920x1080", value_parser = crate::cli::values::size)]
    pub size: [u32; 2],
    /// Scale of the interface without a window
    #[arg(long, default_value_t = 1.0)]
    pub scale: f32,
}

pub fn run(root: &Workspace, game: &str, validate: bool, o: Opts) -> Result<()> {
    skald_editor::log::Log::listen();
    if o.script.is_some() || o.shot.is_some() {
        return headless::run(root, game, validate, &o);
    }
    let ev = EventLoop::new()?;
    ev.set_control_flow(ControlFlow::Poll);
    let mut app = app::App::new(root, game, validate, o)?;
    ev.run_app(&mut app)?;
    app.result
}

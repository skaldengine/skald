//! `skald edit`: verbindet den Editor aus `skald-editor` mit der laufenden Engine, im Fenster oder ohne.
mod again;
mod app;
mod desk;
mod draw;
mod front;
mod headless;
mod input;
mod play;
mod rewind;
mod script;
mod shades;
mod snap;
mod sound;
mod studio;
mod together;
mod windows;

pub use again::{ALONE, double_clicked, start};

use anyhow::Result;
use skald_core::files::Workspace;
use std::path::{Path, PathBuf};
use winit::event_loop::{ControlFlow, EventLoop};

/// Womit der Editor arbeitet: Arbeitsordner und Name des Spiels
pub type Project = (Workspace, String);

#[derive(clap::Args, Clone)]
pub struct Opts {
    /// Begin with the window that creates and opens projects, also inside of a game
    #[arg(long)]
    pub projects: bool,
    /// Nobody sees the console: errors get a window of their own
    #[arg(long, hide = true)]
    pub alone: bool,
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

/// `found`: das Spiel, in dem der Befehl steht, oder warum es keines gibt. `named`: Es stand in `--game`
pub fn open(home: &Path, found: Result<Project>, named: bool, validate: bool, o: Opts) -> Result<()> {
    let project = match found {
        _ if o.projects => None,
        Ok(p) => Some(p),
        // Nur wer kein Spiel nennt und selbst davor sitzt, will eines aussuchen
        Err(e) if named || o.script.is_some() || o.shot.is_some() => return Err(e),
        Err(_) => None,
    };
    run(home, project, validate, o)
}
/// `project`: `None` beginnt mit dem Startfenster
fn run(home: &Path, project: Option<Project>, validate: bool, o: Opts) -> Result<()> {
    skald_editor::log::Log::listen();
    if o.script.is_some() || o.shot.is_some() {
        return headless::run(home, project, validate, &o);
    }
    let ev = EventLoop::new()?;
    ev.set_control_flow(ControlFlow::Poll);
    let mut app = app::App::new(home, project, validate, o);
    ev.run_app(&mut app)?;
    app.result
}

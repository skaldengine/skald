//! `skald edit`: verbindet den Editor aus `skald-editor` mit der laufenden Engine, im Fenster oder ohne.
mod again;
mod app;
mod bare;
mod checks;
mod desk;
mod draw;
mod front;
mod hands;
mod headless;
mod input;
mod pace;
mod perform;
mod play;
mod rewind;
mod script;
mod shades;
mod snap;
mod sound;
mod studio;
mod together;
mod views;
mod windows;

pub use again::{ALONE, double_clicked, start};

use crate::{alert, boot, crash};
use anyhow::Result;
use skald_core::files::Workspace;
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};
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
    /// With --script: without a graphics card too. Pictures are left out, everything else runs
    #[arg(long, requires = "script", conflicts_with = "shot")]
    pub no_gpu: bool,
    /// With --script: write the files that the steps compare with instead of comparing
    #[arg(long, requires = "script")]
    pub accept: bool,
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
    if o.no_gpu {
        return bare::run(home, project, &o);
    }
    if o.script.is_some() || o.shot.is_some() {
        return headless::run(home, project, validate, &o);
    }
    // Vor allem anderen angelegt, also zuletzt abgebaut: Dann sind die Fenster schon zu
    let root = project.as_ref().map_or_else(|| front::nowhere(home), |p| p.0.clone());
    let notes = boot::notes_dir(&root).join("crash");
    crash::watch(&notes);
    let _fell = Fell(o.alone.then_some(notes));
    let ev = EventLoop::new()?;
    let knock = Mutex::new(ev.create_proxy());
    skald_editor::wake::by(Box::new(move || drop(knock.lock().map(|k| k.send_event(())))));
    ev.set_control_flow(ControlFlow::Poll);
    let mut app = app::App::new(home, project, validate, o);
    ev.run_app(&mut app)?;
    app.result
}
/// Ohne Konsole wäre ein Absturz nur ein Fenster, das verschwindet
struct Fell(Option<PathBuf>);
impl Drop for Fell {
    fn drop(&mut self) {
        if let Some(d) = self.0.as_ref().filter(|_| std::thread::panicking()) {
            let text = format!(
                "The editor crashed. What was not saved is offered at the next start. The report is in {}",
                d.display()
            );
            alert::show("Skald crashed", &text);
        }
    }
}

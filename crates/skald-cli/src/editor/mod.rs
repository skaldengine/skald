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

use crate::{alert, boot, crash};
use anyhow::Result;
use skald_core::files::Workspace;
use std::path::{Path, PathBuf};
use winit::event_loop::{ControlFlow, EventLoop};

pub type Project = (Workspace, String);

#[derive(clap::Args, Clone)]
pub struct Opts {
    #[arg(long, help = "Begin with the window that creates and opens projects, also inside of a game")]
    pub projects: bool,
    #[arg(long, hide = true, help = "Nobody sees the console: errors get a window of their own")]
    pub alone: bool,
    #[arg(long, help = "Scene, default is the one opened last, otherwise the start scene of the game")]
    pub scene: Option<String>,
    #[arg(long, help = "No sound while playing")]
    pub mute: bool,
    #[arg(
        long,
        value_name = "FILE",
        help = "Without a window: run the steps in this JSON file (clicks, drags, keys, checks), then quit"
    )]
    pub script: Option<PathBuf>,
    #[arg(long, value_name = "FILE", help = "Without a window: picture of the whole editor after the steps")]
    pub shot: Option<PathBuf>,
    #[arg(long, default_value = "1920x1080", value_parser = crate::cli::values::size, help = "Size of the editor without a window")]
    pub size: [u32; 2],
    #[arg(long, default_value_t = 1.0, help = "Scale of the interface without a window")]
    pub scale: f32,
}

pub fn open(home: &Path, found: Result<Project>, named: bool, validate: bool, o: Opts) -> Result<()> {
    let project = match found {
        _ if o.projects => None,
        Ok(p) => Some(p),
        Err(e) if named || o.script.is_some() || o.shot.is_some() => return Err(e),
        Err(_) => None,
    };
    run(home, project, validate, o)
}
fn run(home: &Path, project: Option<Project>, validate: bool, o: Opts) -> Result<()> {
    skald_editor::log::Log::listen();
    if o.script.is_some() || o.shot.is_some() {
        return headless::run(home, project, validate, &o);
    }
    let root = project.as_ref().map_or_else(|| front::nowhere(home), |p| p.0.clone());
    let notes = boot::notes_dir(&root).join("crash");
    crash::watch(&notes);
    let _fell = Fell(o.alone.then_some(notes));
    let ev = EventLoop::new()?;
    ev.set_control_flow(ControlFlow::Poll);
    let mut app = app::App::new(home, project, validate, o);
    ev.run_app(&mut app)?;
    app.result
}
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

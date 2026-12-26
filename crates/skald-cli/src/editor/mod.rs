mod acts;
mod again;
mod agents;
mod app;
mod bare;
mod checks;
mod desk;
mod draw;
mod front;
mod halt;
mod hands;
mod headless;
mod held;
mod input;
mod pace;
mod perform;
mod permit;
mod play;
mod quality;
mod rewind;
mod script;
mod shades;
mod snap;
mod sound;
mod studio;
mod together;
mod views;
mod wake;
mod windows;

pub use again::{ALONE, double_clicked, start};

use crate::{alert, boot, crash, new};
use anyhow::Result;
use skald_core::files::Workspace;
use skald_editor::projects::{examples::ONLINE, make::LOAD};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};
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
    #[arg(
        long,
        requires = "script",
        conflicts_with = "shot",
        help = "With --script: without a graphics card too. Pictures are left out, everything else runs"
    )]
    pub no_gpu: bool,
    #[arg(
        long,
        requires = "script",
        help = "With --script: write the files that the steps compare with instead of comparing"
    )]
    pub accept: bool,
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
    LOAD.get_or_init(|| new::complete);
    ONLINE.get_or_init(new::online);
    if o.no_gpu {
        return bare::run(home, project, &o);
    }
    if o.script.is_some() || o.shot.is_some() {
        return headless::run(home, project, validate, &o);
    }
    let root = project.as_ref().map_or_else(|| front::nowhere(home), |p| p.0.clone());
    let notes = boot::notes_dir(&root).join("crash");
    crash::watch(&notes);
    let _fell = Fell(o.alone.then_some(notes));
    let ev = EventLoop::with_user_event().build()?;
    let knock = Mutex::new(ev.create_proxy());
    skald_editor::wake::by(Box::new(move || drop(knock.lock().map(|k| k.send_event(wake::Wake::Knock)))));
    ev.set_control_flow(ControlFlow::Poll);
    let mut app = app::App::new(home, project, validate, o, ev.create_proxy());
    ev.run_app(&mut app)?;
    app.end()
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

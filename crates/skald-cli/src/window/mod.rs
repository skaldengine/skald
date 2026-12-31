mod app;
mod backdrop;
pub mod begin;
mod bench;
mod canvas;
mod desk;
mod display;
mod events;
mod loading;
mod pace;
mod page;
mod screen;
mod watch;

use crate::{boot, crash, engine::Img};
use anyhow::{Context, Result};
use app::{App, State};
use screen::{Progress, Screen};
use skald_core::{assets::Assets, files::Workspace, settings::Val};
use std::path::{Path, PathBuf};
use winit::{event_loop::ControlFlow, window::WindowAttributes};

pub fn loading_screen(root: &Workspace, game: &str, size: [u32; 2], share: f32, set: &[String]) -> Result<Img> {
    let mut a = Assets::open(root, game)?;
    for t in set {
        let (k, v) = t.split_once('=').with_context(|| format!("--set {t}: expected key=value"))?;
        a.desk.settings.insist(k, Val::parse(v)).map_err(anyhow::Error::msg)?;
    }
    let stage = (share.clamp(0.0, 1.0) * 5.0) as usize;
    Screen::new(&a)?
        .picture(size, &Progress { bar: share, fade: 1.0, time: 0.7, stage, first: true, left: Some(3), error: None })
}

pub fn dress(w: WindowAttributes) -> WindowAttributes {
    #[cfg(windows)]
    {
        use winit::{
            dpi::PhysicalSize,
            platform::windows::{IconExtWindows, WindowAttributesExtWindows},
            window::Icon,
        };
        let icon = |n| Icon::from_resource(1, Some(PhysicalSize::new(n, n))).ok();
        w.with_window_icon(icon(24)).with_taskbar_icon(icon(64))
    }
    #[cfg(target_os = "linux")]
    {
        let me = std::env::current_exe().ok();
        match me.as_ref().and_then(|p| p.file_name()).and_then(|n| n.to_str()) {
            Some(n) => winit::platform::wayland::WindowAttributesExtWayland::with_name(w, n, n),
            None => w,
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    w
}

pub struct Opts {
    pub root: Workspace,
    pub game: String,
    pub scene: Option<String>,
    pub validate: bool,
    pub mode: Option<&'static str>,
    pub size: [u32; 2],
    pub vsync: bool,
    pub save: Option<PathBuf>,
    pub prefs: Option<PathBuf>,
    pub dev: bool,
    pub mute: bool,
    pub bench: Option<f32>,
    pub after: f32,
    pub frames: Option<PathBuf>,
    pub hitches: bool,
    pub bot: Option<String>,
    pub set: Vec<String>,
    pub link: crate::link::Link,
}

pub fn run(o: Opts) -> Result<()> {
    crash::watch(&boot::notes_dir(&o.root).join("crash"));
    let ev = begin::begin::<()>()?;
    ev.set_control_flow(ControlFlow::Poll);
    let mut app = App::new(o)?;
    ev.run_app(&mut app)?;
    if let Some(State::Running(s)) = &mut app.state {
        s.store(true);
        s.keep_prefs(true);
    }
    if app.result.is_ok() && skald_gpu::is_making() {
        crate::leave::end(0);
    }
    app.result
}

pub fn saves_dir(root: &Workspace, game: &str, dev: bool) -> PathBuf {
    match boot::own_dir(root, game).filter(|_| !dev) {
        Some(d) => d.join("saves"),
        None => root.join("cache/saves").join(game),
    }
}
pub fn save_path(root: &Workspace, game: &str, dev: bool) -> PathBuf {
    match boot::own_dir(root, game).filter(|_| !dev) {
        Some(d) => carried(&d),
        None => root.join("cache").join(format!("save-{game}.json")),
    }
}
fn carried(dir: &Path) -> PathBuf {
    let (new, old) = (dir.join("save.json"), dir.join("spielstand.json"));
    if !new.exists() && old.exists() && std::fs::rename(&old, &new).is_err() {
        return old;
    }
    new
}
pub fn prefs_path(root: &Workspace, game: &str, dev: bool) -> PathBuf {
    match boot::own_dir(root, game).filter(|_| !dev) {
        Some(d) => d.join("settings.toml"),
        None => root.join("cache").join(format!("settings-{game}.toml")),
    }
}

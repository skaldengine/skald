//! Spielfenster: Ladebildschirm, während Shader und Modelle vorbereitet werden, danach das laufende Spiel.
mod app;
mod backdrop;
mod bench;
mod canvas;
mod desk;
mod display;
mod events;
mod loading;
mod pace;
mod screen;
mod watch;

use crate::{boot, crash, engine::Img};
use anyhow::{Context, Result};
use app::{App, State};
use screen::{Progress, Screen};
use skald_core::{assets::Assets, files::Workspace, settings::Val};
use std::path::PathBuf;
use winit::{
    event_loop::{ControlFlow, EventLoop},
    window::WindowAttributes,
};

/// Ein Bild des Ladebildschirms, ohne Karte
pub fn loading_screen(root: &Workspace, game: &str, size: [u32; 2], share: f32, set: &[String]) -> Result<Img> {
    let mut a = Assets::open(root, game)?;
    for t in set {
        let (k, v) = t.split_once('=').with_context(|| format!("--set {t}: expected key=value"))?;
        a.desk.settings.set(k, Val::parse(v)).map_err(anyhow::Error::msg)?;
    }
    let stage = (share.clamp(0.0, 1.0) * 5.0) as usize;
    Screen::new(&a)?.picture(size, &Progress { bar: share, fade: 1.0, time: 0.7, stage, first: true, error: None })
}

/// Dem Fenster das Symbol des Programms geben, siehe `build.rs`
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
    // Linux sucht das Symbol in einer `.desktop`-Datei und erkennt sie daran, dass sie wie das Programm heißt. Der Name
    // gilt unter Wayland und unter X11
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
    /// Fenstermodus von der Kommandozeile, `None` = wie eingestellt
    pub mode: Option<&'static str>,
    pub size: [u32; 2],
    pub vsync: bool,
    pub save: Option<PathBuf>,
    /// Einstellungen des Spielers. `None`: weder lesen noch schreiben
    pub prefs: Option<PathBuf>,
    pub dev: bool,
    pub mute: bool,
    /// So viele Sekunden messen, das Ergebnis ausgeben und beenden
    pub bench: Option<f32>,
    /// Ruckler aufzeichnen
    pub hitches: bool,
    /// Testspieler, der statt der Tastatur spielt
    pub bot: Option<String>,
    /// Gewünschte Qualität, je `schlüssel=wert`
    pub set: Vec<String>,
    /// Mit anderen zusammen
    pub link: crate::link::Link,
}

pub fn run(o: Opts) -> Result<()> {
    crash::watch(&boot::notes_dir(&o.root).join("crash"));
    let ev = EventLoop::new()?;
    ev.set_control_flow(ControlFlow::Poll);
    let mut app = App::new(o)?;
    ev.run_app(&mut app)?;
    if let Some(State::Running(s)) = &mut app.state {
        s.store(true);
        s.keep_prefs(true);
    }
    app.result
}

/// Ordner für Spielstände, neben der Datei aus [`save_path`]. Eine Datei je Platz, das vertragen auch Cloud-Ordner
pub fn saves_dir(root: &Workspace, game: &str, dev: bool) -> PathBuf {
    match boot::own_dir(root, game).filter(|_| !dev) {
        Some(d) => d.join("saves"),
        None => root.join("cache/saves").join(game),
    }
}
/// Spielstand-Datei: im Dev-Modus im Projekt, sonst im Benutzerordner.
pub fn save_path(root: &Workspace, game: &str, dev: bool) -> PathBuf {
    match boot::own_dir(root, game).filter(|_| !dev) {
        Some(d) => d.join("spielstand.json"),
        None => root.join("cache").join(format!("save-{game}.json")),
    }
}
/// Datei mit den Einstellungen, neben dem Spielstand
pub fn prefs_path(root: &Workspace, game: &str, dev: bool) -> PathBuf {
    match boot::own_dir(root, game).filter(|_| !dev) {
        Some(d) => d.join("settings.toml"),
        None => root.join("cache").join(format!("settings-{game}.toml")),
    }
}

//! Spielfenster: Ladebildschirm, während Shader und Modelle vorbereitet werden, danach das laufende Spiel.
mod app;
mod backdrop;
mod bench;
mod canvas;
mod events;
mod loading;
mod screen;

use anyhow::Result;
use app::{App, State};
use std::path::{Path, PathBuf};
use winit::event_loop::{ControlFlow, EventLoop};

pub struct Opts {
    pub root: PathBuf,
    pub game: String,
    pub scene: Option<String>,
    pub validate: bool,
    pub fullscreen: bool,
    pub size: [u32; 2],
    pub vsync: bool,
    pub save: Option<PathBuf>,
    pub dev: bool,
    pub mute: bool,
    /// So viele Sekunden messen, das Ergebnis ausgeben und beenden
    pub bench: Option<f32>,
    /// Testspieler, der statt der Tastatur spielt
    pub bot: Option<String>,
}

pub fn run(o: Opts) -> Result<()> {
    let ev = EventLoop::new()?;
    ev.set_control_flow(ControlFlow::Poll);
    let mut app = App::new(o)?;
    ev.run_app(&mut app)?;
    if let Some(State::Running(s)) = &mut app.state {
        s.store(true);
    }
    app.result
}

/// Spielstand-Datei: im Dev-Modus im Projekt, sonst im Benutzerordner.
pub fn save_path(root: &Path, game: &str, dev: bool) -> PathBuf {
    let home = || std::env::home_dir().filter(|_| cfg!(unix)).map(|h| h.join(".local/share").into());
    match std::env::var_os("APPDATA").or_else(|| std::env::var_os("XDG_DATA_HOME")).or_else(home).filter(|_| !dev) {
        Some(d) => PathBuf::from(d).join(game).join("spielstand.json"),
        None => root.join("cache").join(format!("save-{game}.json")),
    }
}

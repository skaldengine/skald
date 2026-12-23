//! Spielfenster: Ladebildschirm, während Shader und Modelle vorbereitet werden, danach das laufende Spiel.
mod app;
mod backdrop;
mod bench;
mod canvas;
mod events;
mod loading;
mod screen;
mod watch;

use crate::boot;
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
    /// Gewünschte Qualität, je `schlüssel=wert`
    pub quality: Vec<String>,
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
    match boot::user_dir(game).filter(|_| !dev) {
        Some(d) => d.join("spielstand.json"),
        None => root.join("cache").join(format!("save-{game}.json")),
    }
}

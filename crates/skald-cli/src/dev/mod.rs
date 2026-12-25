//! Dev-Modus: Dateien beobachten, sofort neu laden, vorher und nachher vergleichen, Befehle annehmen.
mod apply;
mod cook;
mod files;
mod headless;
mod install;
mod link;
mod lock;
mod reload;
mod server;
mod world;

pub use headless::headless;
pub use link::{ask, ensure};
pub use lock::By;

use crate::{
    commands,
    engine::{Eye, Img},
    see::space::Shelf,
    session::Session,
};
use anyhow::{Context, Result};
use cook::Kitchen;
use files::{Files, Kind};
use serde_json::{Value, json};
use server::Request;
use skald_core::files::Workspace;
use skald_render::MaterialDesc;
use std::{
    path::{Path, PathBuf},
    sync::mpsc::Receiver,
    time::Instant,
};

pub struct Dev {
    pub root: Workspace,
    /// Ausgaben: Bilder, Berichte
    pub dir: PathBuf,
    /// Ansicht für Bilder und Vergleiche. Leer = Spielkamera
    pub eye: Eye,
    pub mats: Vec<(String, MaterialDesc)>,
    /// Bericht zur letzten Änderung
    pub last: Option<Value>,
    pub quit: bool,
    /// Im Editor: Änderungen ohne Bilder davor und danach einspielen, er zeigt sie ohnehin sofort
    pub light: bool,
    /// Im Editor steht beim Bearbeiten eine Welt ohne Skript
    pub still: bool,
    /// Geänderte Dateien, für den Editor
    pub changed: Vec<PathBuf>,
    /// Ein Modell ist fertig aufbereitet, die Welt des Editors hat noch seine alten Maße
    pub remade: bool,
    pub heard: bool,
    /// Oberflächen der Modelle für `describe` und `inspect`
    pub shelf: Shelf,
    id: u64,
    files: Files,
    kitchen: Kitchen,
    requests: Receiver<Request>,
}

impl Dev {
    pub fn start(root: &Workspace, game: &str, by: By) -> Result<Self> {
        if let Some(why) = lock::taken(root) {
            anyhow::bail!("{why}");
        }
        let dir = root.join("cache/dev");
        std::fs::create_dir_all(&dir).with_context(|| {
            format!(
                "{} cannot be created. Skald keeps what it makes in the folder of the project: move the project to a \
                 place you may write to",
                dir.display()
            )
        })?;
        Ok(Self {
            root: root.clone(),
            dir,
            eye: Eye::default(),
            mats: vec![],
            last: None,
            quit: false,
            light: false,
            still: false,
            changed: vec![],
            remade: false,
            heard: false,
            shelf: Shelf::default(),
            id: 0,
            files: Files::watch(root, game)?,
            kitchen: Kitchen::new(),
            requests: server::serve(root, game, by)?,
        })
    }
    /// Hat sich irgendeine Datei geändert? Für den Neustart nach einem Ladefehler.
    pub fn touched(&mut self) -> bool {
        self.files.touched()
    }
    pub fn waits(&self) -> bool {
        !self.files.is_idle() || !self.kitchen.is_idle()
    }
    /// Weg dieser Datei im Spiel oder in einem seiner Pakete
    pub fn within<'a>(&self, p: &'a Path) -> Option<&'a Path> {
        self.files.within(p)
    }
    /// Geht es um ein Modell oder eine Textur? Ins Spiel kommt so etwas erst, wenn es aufbereitet ist
    pub fn is_art(&self, p: &Path) -> bool {
        matches!(self.files.kind(p), Some(Kind::Art(_) | Kind::Fabrics))
    }
    pub fn is_shader(&self, p: &Path) -> bool {
        self.files.kind(p) == Some(Kind::Shader)
    }

    /// Einmal je Bild: Dateien und Befehle abarbeiten. Rückgabe: beenden.
    pub fn pump(&mut self, s: &mut Session) -> Result<bool> {
        if self.mats.is_empty() {
            self.mats = s.e.a.materials()?;
        }
        self.reload(s)?;
        while let Ok(r) = self.requests.try_recv() {
            self.heard = true;
            let t = Instant::now();
            let v = match commands::run(self, s, &r.cmd, &r.args) {
                Ok(v) => json!({"ok": v}),
                Err(e) => json!({"error": format!("{e:#}")}),
            };
            log::info!("Command {} {} ({:.0} ms)", r.cmd, Value::Object(r.args), t.elapsed().as_secs_f32() * 1000.0);
            r.reply.send(v).ok();
        }
        Ok(self.quit)
    }

    /// Bild vom jetzigen Moment, unabhängig vom Verlauf davor.
    pub fn picture(&mut self, s: &mut Session, frames: u32, ui: bool) -> Result<Img> {
        let mut keep = std::mem::take(&mut s.e.game.world.borrow_mut().ui.items);
        // Dev-Anzeige gehört nicht ins Bild
        keep.truncate(s.game_ui(keep.len()));
        if ui {
            s.e.game.world.borrow_mut().ui.items.clone_from(&keep);
        }
        let i = s.e.settle(&self.eye, frames, true);
        s.e.game.world.borrow_mut().ui.items = keep;
        i
    }
}
impl Drop for Dev {
    fn drop(&mut self) {
        std::fs::remove_file(link::info(&self.root)).ok();
    }
}

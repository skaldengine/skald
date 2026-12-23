//! Spielablauf Bild für Bild: ticken, zeichnen, messen, Auflösung nachregeln, Spielstand sichern.
mod detect;
mod meter;
mod overlay;
mod regulate;
#[cfg(feature = "dev")]
mod warnings;

#[cfg(feature = "dev")]
pub use warnings::warnings;

use crate::engine::{Engine, Eye};
use anyhow::Result;
use meter::Meter;
use skald_core::{input::Input, settings::Saved};
use skald_gpu::Swapchain;
use skald_render::Overlay;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

/// Abschnitte beim Laden, passend zu `LOAD`
pub const STAGES: [&str; 5] =
    ["Graphics card", "Preparing shaders", "Loading models", "Loading textures", "Building the world"];

pub struct Session {
    pub e: Engine,
    pub meter: Meter,
    /// Letztes Bild: Schritt und Zeichnen samt Warten (ms)
    pub spent: [f32; 2],
    /// Auflösung selbst anpassen, damit die Bildrate hält
    pub auto_scale: bool,
    pub paused: bool,
    pub overlay: u32,
    /// Fehler, den das Skript zuletzt gemeldet hat. Das Spiel steht dann, bis er behoben ist.
    pub error: Option<String>,
    /// Fehler in einer Datei, während der letzte funktionierende Stand weiterläuft
    pub banner: Option<String>,
    pub save: Option<PathBuf>,
    /// Datei der Einstellungen und was darin steht
    pub prefs: Option<PathBuf>,
    kept: Saved,
    wrote: Instant,
    pub note: Option<(String, Instant)>,
    saved: Instant,
    last: Instant,
    calm: u32,
    ui_len: usize,
}

impl Session {
    pub fn new(e: Engine) -> Self {
        let kept = e.a.desk.settings.saved.clone();
        Self {
            e,
            meter: Meter::default(),
            spent: [0.0; 2],
            auto_scale: true,
            paused: false,
            overlay: 0,
            error: None,
            banner: None,
            save: None,
            prefs: None,
            kept,
            wrote: Instant::now(),
            note: None,
            saved: Instant::now(),
            last: Instant::now(),
            calm: 0,
            ui_len: 0,
        }
    }
    /// Ein Bild. Rückgabe: Fenster muss neu angelegt werden.
    pub fn frame(&mut self, input: Input, swap: Option<&Swapchain>) -> Result<bool> {
        self.frame_with(input, swap, None)
    }
    /// Dasselbe, `top` zeichnet danach weiter
    pub fn frame_with(
        &mut self,
        input: Input,
        swap: Option<&Swapchain>,
        top: Option<&mut dyn Overlay>,
    ) -> Result<bool> {
        let t = Instant::now();
        // Der echte Abstand, `input.dt` ist geglättet und begrenzt
        let real = (t - self.last).as_secs_f32().min(1.0) * 1000.0;
        self.last = t;
        let halts = self.halts();
        if !halts && self.error.is_none() {
            self.step(if self.paused { Input { dt: input.dt, ..Default::default() } } else { input });
        }
        let cpu = t.elapsed().as_secs_f32() * 1000.0;
        if !halts && self.error.is_none() {
            self.ui_len = self.e.game.world.borrow().ui.items.len();
        } else {
            // Ohne Schritt bliebe die alte Anzeige liegen und würde immer dicker
            self.e.game.world.borrow_mut().ui.items.truncate(self.ui_len);
        }
        if halts || self.overlay > 0 || self.error.is_some() || self.banner.is_some() || self.note.is_some() {
            self.draw_overlay();
        }
        let t = Instant::now();
        let stale = self.e.draw_with(swap, &Eye::default(), top)?;
        self.spent = [cpu, t.elapsed().as_secs_f32() * 1000.0];
        let gpu = self.e.gpu_ms();
        self.meter.push([real, cpu, gpu]);
        if self.paused {
            // Im Hintergrund taktet die Karte herunter, diese Zeiten zählen nicht
            self.calm = 0;
        } else if self.auto_scale && self.e.applied.auto {
            self.regulate();
        }
        self.tell();
        self.store(false);
        self.keep_prefs(false);
        Ok(stale)
    }
    /// Steht das Spiel? Mit anderen verbunden läuft es immer weiter, sonst flöge man bei ihnen hinaus
    pub fn halts(&self) -> bool {
        self.paused && !self.e.game.is_online()
    }
    /// Ohne Fenster und mit anderen verbunden: so viele Schritte, wie Zeit verging
    pub fn live(&mut self) {
        let dt = self.last.elapsed().as_secs_f32();
        if dt >= 1.0 / 60.0 && self.error.is_none() && self.e.game.is_online() {
            self.last = Instant::now();
            self.step(Input { dt: dt.min(0.05), ..Default::default() });
            self.e.backlog.append(&mut self.e.game.world.borrow_mut().stamps);
        }
    }
    /// Nur rechnen. Skriptfehler halten das Spiel an, statt es zu beenden.
    pub fn step(&mut self, input: Input) {
        if let Err(e) = self.e.tick(input) {
            let m = format!("{e:#}");
            log::error!("{m}");
            self.error = Some(m);
        }
    }
    /// Viele Schritte auf einmal rechnen. Nur die letzten 30 werden gezeichnet, damit Verlauf und Spuren stimmen.
    pub fn advance(&mut self, i: Input, frames: u32, eye: &Eye) -> Result<()> {
        let (begin, live) = (Instant::now(), self.e.game.is_online());
        for k in 0..frames {
            if live {
                // Der Server lässt niemanden schneller laufen als die Uhr
                std::thread::sleep(Duration::from_secs_f32(i.dt * k as f32).saturating_sub(begin.elapsed()));
                self.last = Instant::now();
            }
            self.step(i.clone());
            if let Some(e) = &self.error {
                anyhow::bail!("{e}");
            }
            if frames - k <= 30 {
                self.e.draw(None, eye)?;
            } else {
                let mut w = self.e.game.world.borrow_mut();
                self.e.backlog.append(&mut w.stamps);
            }
        }
        Ok(())
    }
    /// Wie viele der Zeichen auf dem Schirm zum Spiel gehören, der Rest ist Dev-Anzeige.
    pub fn game_ui(&self, all: usize) -> usize {
        if self.meter.frames.is_empty() { all } else { self.ui_len.min(all) }
    }
    /// Spielstand auf die Platte schreiben, höchstens einmal pro Sekunde.
    pub fn store(&mut self, now: bool) {
        if now {
            self.e.a.saves.finish();
        }
        let Some(p) = &self.save else { return };
        let mut w = self.e.game.world.borrow_mut();
        if !w.store_dirty || (!now && self.saved.elapsed() < Duration::from_secs(1)) {
            return;
        }
        w.store_dirty = false;
        self.saved = Instant::now();
        let r = p.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| {
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, serde_json::to_vec_pretty(&w.store).unwrap_or_default())?;
            std::fs::rename(tmp, p)
        });
        if let Err(e) = r {
            log::warn!("The save file could not be written: {e}");
        }
    }
    /// Geänderte Einstellungen sichern, höchstens einmal pro Sekunde: wer an einem Regler zieht, ändert sie dauernd
    pub fn keep_prefs(&mut self, now: bool) {
        let Some(p) = &self.prefs else { return };
        let s = &self.e.a.desk.settings;
        if s.saved == self.kept || (!now && self.wrote.elapsed() < Duration::from_secs(1)) {
            return;
        }
        self.wrote = Instant::now();
        self.kept = s.saved.clone();
        if let Err(e) = s.write(p) {
            log::warn!("The settings could not be saved: {e:#}");
        }
    }
    pub fn load_store(p: &std::path::Path) -> serde_json::Map<String, serde_json::Value> {
        std::fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
}

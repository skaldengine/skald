//! Spielablauf Bild für Bild: ticken, zeichnen, messen, Auflösung nachregeln, Spielstand sichern.
mod meter;
mod overlay;
#[cfg(feature = "dev")]
mod warnings;

#[cfg(feature = "dev")]
pub use warnings::warnings;

use crate::engine::{Engine, Eye};
use anyhow::Result;
use meter::Meter;
use skald_core::input::Input;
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
    pub note: Option<(String, Instant)>,
    saved: Instant,
    last: Instant,
    calm: u32,
    ui_len: usize,
}
const STEPS: [f32; 8] = [0.45, 0.5, 0.56, 0.62, 0.67, 0.75, 0.85, 1.0];

impl Session {
    pub fn new(e: Engine) -> Self {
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
            note: None,
            saved: Instant::now(),
            last: Instant::now(),
            calm: 0,
            ui_len: 0,
        }
    }
    pub fn budget(&self) -> f32 {
        let i = &self.e.a.info;
        if i.gpu_budget_ms > 0.0 { i.gpu_budget_ms } else { 1000.0 / i.fps.max(1) as f32 * 0.9 }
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
        if !self.paused && self.error.is_none() {
            self.step(input);
        }
        let cpu = t.elapsed().as_secs_f32() * 1000.0;
        if !self.paused && self.error.is_none() {
            self.ui_len = self.e.game.world.borrow().ui.items.len();
        } else {
            // Ohne Schritt bliebe die alte Anzeige liegen und würde immer dicker
            self.e.game.world.borrow_mut().ui.items.truncate(self.ui_len);
        }
        if self.paused || self.overlay > 0 || self.error.is_some() || self.banner.is_some() || self.note.is_some() {
            self.draw_overlay();
        }
        let t = Instant::now();
        let stale = self.e.draw_with(swap, &Eye::default(), top)?;
        self.spent = [cpu, t.elapsed().as_secs_f32() * 1000.0];
        let gpu: f32 = self.e.gpu.timings.lock().iter().map(|x| x.1).sum();
        self.meter.push([real, cpu, gpu]);
        if self.paused {
            // Im Hintergrund taktet die Karte herunter, diese Zeiten zählen nicht
            self.calm = 0;
        } else if self.auto_scale {
            self.regulate();
        }
        self.store(false);
        Ok(stale)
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
        for k in 0..frames {
            self.step(i);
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
    fn regulate(&mut self) {
        self.calm += 1;
        if self.calm < 45 {
            return;
        }
        let [real, _, g] = self.meter.avg(30);
        // Eine wenig belastete Karte taktet herunter und braucht dann länger, ohne dass ein Bild ausfällt:
        // erst weniger zeichnen, wenn die Bildrate wirklich leidet und die Karte der Grund dafür ist.
        // Ein schlafender Bildschirm nimmt nur vier Bilder je Sekunde an, daran ändert die Auflösung nichts.
        let late = real > 1000.0 / self.e.a.info.fps.max(1) as f32 * 1.03;
        let (b, now) = (self.budget(), self.e.r.quality.scale);
        let i = STEPS.iter().position(|s| *s >= now - 0.01).unwrap_or(STEPS.len() - 1);
        let next = if late && g > b && g > real * 0.5 && i > 0 {
            STEPS[i - 1]
        } else if self.calm > 240
            && i + 1 < STEPS.len()
            && STEPS[i + 1] <= 0.76
            && g * (STEPS[i + 1] / now).powi(2) < b * 0.86
        {
            STEPS[i + 1]
        } else {
            return;
        };
        log::info!(
            "Resolution {:.0} % → {:.0} % (GPU {g:.1} ms, target {b:.1} ms, frame interval {real:.1} ms)",
            now * 100.0,
            next * 100.0
        );
        self.e.r.quality.scale = next;
        self.calm = 0;
    }
    /// Spielstand auf die Platte schreiben, höchstens einmal pro Sekunde.
    pub fn store(&mut self, now: bool) {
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
    pub fn load_store(p: &std::path::Path) -> serde_json::Map<String, serde_json::Value> {
        std::fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
}

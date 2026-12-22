//! Spielablauf Bild für Bild: ticken, zeichnen, messen, Auflösung nachregeln, Spielstand sichern.
use crate::engine::{Engine, Eye};
use anyhow::Result;
use skald_core::{input::Input, ui::Text};
use skald_gpu::Swapchain;
use std::{
    collections::VecDeque,
    path::PathBuf,
    time::{Duration, Instant},
};

/// Abschnitte beim Laden, passend zu `LOAD`
pub const STAGES: [&str; 5] =
    ["Graphics card", "Preparing shaders", "Loading textures", "Loading models", "Building the world"];

/// Messwerte der letzten Bilder
#[derive(Default)]
pub struct Meter {
    /// Bildabstand, Rechenzeit CPU, Zeit GPU (ms)
    pub frames: VecDeque<[f32; 3]>,
}
impl Meter {
    pub fn push(&mut self, v: [f32; 3]) {
        self.frames.push_back(v);
        if self.frames.len() > 600 {
            self.frames.pop_front();
        }
    }
    pub fn avg(&self, n: usize) -> [f32; 3] {
        let k = self.frames.len().min(n).max(1) as f32;
        let mut s = [0.0; 3];
        for f in self.frames.iter().rev().take(n) {
            (0..3).for_each(|i| s[i] += f[i] / k);
        }
        s
    }
    /// Bildabstand, den nur 1 % der Bilder überschreiten
    pub fn worst(&self) -> f32 {
        let mut v: Vec<f32> = self.frames.iter().map(|f| f[0]).collect();
        v.sort_by(f32::total_cmp);
        v.get((v.len() as f32 * 0.99) as usize).or(v.last()).copied().unwrap_or(0.0)
    }
}

pub struct Session {
    pub e: Engine,
    pub meter: Meter,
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
        let stale = self.e.draw(swap, &Eye::default())?;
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

    fn draw_overlay(&mut self) {
        let m = self.meter.avg(60);
        let (used, total) = self.e.gpu.memory();
        let tm = self.e.timings();
        let budget = self.budget();
        let size = self.e.r.render_size();
        let mut w = self.e.game.world.borrow_mut();
        let ui = &mut w.ui;
        let mut line = |x: f32, y: f32, s: &str, c: [f32; 4], size: f32| {
            ui.text(x, y, s, Text { size, color: c, shadow: 0.9, ..Default::default() });
        };
        const W: [f32; 4] = [0.92, 0.95, 1.0, 1.0];
        if self.overlay > 0 {
            let col = if m[2] > budget { [1.0, 0.45, 0.3, 1.0] } else { [0.55, 1.0, 0.65, 1.0] };
            line(
                24.0,
                42.0,
                &format!("{:.0} FRAMES/S   GPU {:.1} MS   CPU {:.1} MS", 1000.0 / m[0].max(0.1), m[2], m[1]),
                col,
                18.0,
            );
            line(
                24.0,
                70.0,
                &format!(
                    "{}×{} → {}×{}   {:.1} OF {:.1} GB",
                    size[0],
                    size[1],
                    self.e.size[0],
                    self.e.size[1],
                    used as f32 / 1e9,
                    total as f32 / 1e9
                ),
                W,
                14.0,
            );
            if self.overlay > 1 {
                let mut t: Vec<_> = tm.iter().filter(|x| x.1 > 0.15).collect();
                t.sort_by(|a, b| b.1.total_cmp(&a.1));
                for (i, (n, v)) in t.iter().enumerate() {
                    line(24.0, 100.0 + i as f32 * 24.0, &format!("{v:.2}   {n}"), W, 13.0);
                }
            }
        }
        if self.paused {
            line(24.0, 1050.0, "PAUSED", [1.0, 0.8, 0.4, 1.0], 18.0);
        }
        if let Some(e) = self.error.as_ref().or(self.banner.as_ref()) {
            let rows: Vec<String> = e.lines().flat_map(|l| ui_wrap(l, 110)).take(14).collect();
            let h = 70.0 + rows.len() as f32 * 28.0;
            ui.rect(60.0, 120.0, 1400.0, h, [0.16, 0.02, 0.02, 0.92], 12.0, 0.0);
            ui.text(
                90.0,
                162.0,
                if self.error.is_some() {
                    "SCRIPT ERROR, THE GAME IS STOPPED"
                } else {
                    "ERROR IN A FILE, THE LAST WORKING STATE KEEPS RUNNING"
                },
                Text { size: 20.0, color: [1.0, 0.5, 0.4, 1.0], spacing: 2.0, ..Default::default() },
            );
            for (i, r) in rows.iter().enumerate() {
                ui.text(90.0, 198.0 + i as f32 * 28.0, r, Text { size: 15.0, ..Default::default() });
            }
        } else if let Some((n, t)) = &self.note {
            let a = (5.0 - t.elapsed().as_secs_f32()).clamp(0.0, 1.0);
            ui.text(
                ui.width - 30.0,
                42.0,
                n,
                Text { size: 15.0, align: 1.0, color: [0.7, 0.9, 1.0, a], shadow: 0.9, ..Default::default() },
            );
            if a <= 0.0 {
                self.note = None;
            }
        }
    }
}
fn ui_wrap(s: &str, n: usize) -> Vec<String> {
    s.chars().collect::<Vec<_>>().chunks(n).map(|c| c.iter().collect()).collect()
}

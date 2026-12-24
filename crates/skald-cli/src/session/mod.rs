//! Spielablauf Bild für Bild: ticken, zeichnen, messen, Auflösung nachregeln, Spielstand sichern.
mod detect;
mod meter;
mod overlay;
mod regulate;
#[cfg(feature = "dev")]
mod warnings;

#[cfg(feature = "dev")]
pub use warnings::{slow_lines, warnings};

use crate::engine::{Engine, Eye};
use anyhow::Result;
use meter::Meter;
use skald_core::{input::Input, net::Halt, settings::Saved};
use skald_gpu::Swapchain;
use skald_render::Overlay;
use skald_work::{Clock, Recent, part};
use std::{
    path::PathBuf,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

/// Abschnitte beim Laden, passend zu `LOAD`
pub const STAGES: [&str; 5] =
    ["Graphics card", "Preparing shaders", "Loading models", "Loading textures", "Building the world"];

pub struct Session {
    pub e: Engine,
    pub meter: Meter,
    /// Letztes Bild: Schritt, Zeichnen und Warten auf die Karte (ms)
    pub spent: [f32; 3],
    /// Das Zeichnen läuft neben dem nächsten Schritt her
    pub apart: bool,
    /// So lange wartete das Spiel dann auf das Zeichnen (ms)
    pub blocked: f32,
    /// Renderauflösung des letzten Bildes
    pub scale: f32,
    /// Die letzten Bilder, zerlegt in ihre Abschnitte auf dem Prozessor
    pub work: Recent,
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
    /// Der Spielstand ließ sich zuletzt nicht schreiben, und das steht schon im Protokoll
    stuck: bool,
    last: Instant,
    /// Abstand zum vorigen Bild (ms)
    real: f32,
    /// Geglättet: Abstand, Prozessor, Karte (ms), und seit wie vielen Bildern es so läuft
    load: [f32; 3],
    /// So lange dauern ein Schritt und das Sammeln für ein Bild nebenher (ms), eher zu viel als zu wenig
    lead: [f32; 2],
    since: u32,
    calm: u32,
    ui_len: usize,
}

/// Mittel, das schnell steigt und langsam fällt
fn lean(mean: &mut f32, now: f32) {
    let more = now - *mean;
    *mean += more * if more > 0.0 { 0.5 } else { 0.1 };
}
impl Session {
    pub fn new(e: Engine) -> Self {
        let kept = e.a.desk.settings.saved.clone();
        // Beim Entwickeln beginnt das Spiel auch ohne einen kaputten Shader
        let banner = e.r.res.misfit().err().map(|e| format!("{e:#}"));
        banner.iter().for_each(|b| log::error!("{b}"));
        Self {
            e,
            meter: Meter::default(),
            spent: [0.0; 3],
            apart: false,
            blocked: 0.0,
            scale: 1.0,
            work: Recent::default(),
            auto_scale: true,
            paused: false,
            overlay: 0,
            error: None,
            banner,
            save: None,
            prefs: None,
            kept,
            wrote: Instant::now(),
            note: None,
            saved: Instant::now(),
            stuck: false,
            last: Instant::now(),
            real: 0.0,
            load: [0.0; 3],
            lead: [0.0; 2],
            since: 0,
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
        self.play(input);
        self.show(swap, top)
    }
    /// Erste Hälfte eines Bildes: ein Schritt des Spiels
    pub fn play(&mut self, input: Input) {
        skald_work::begin(Clock::Wall);
        let t = Instant::now();
        // Der echte Abstand, `input.dt` ist geglättet und begrenzt
        let real = (t - self.last).as_secs_f32().min(1.0) * 1000.0;
        self.last = t;
        if !self.halts() && self.error.is_none() {
            part!("step");
            self.step(if self.paused { Input { dt: input.dt, ..Default::default() } } else { input });
        }
        self.spent[0] = t.elapsed().as_secs_f32() * 1000.0;
        self.real = real;
        lean(&mut self.lead[0], self.spent[0]);
    }
    /// Zweite Hälfte: zeichnen und nachsehen, wie lange alles dauerte
    pub fn show(&mut self, swap: Option<&Swapchain>, top: Option<&mut dyn Overlay>) -> Result<bool> {
        // Was das Bild davor noch ändern will, steht fest, bevor dieses vielleicht nebenher entsteht
        self.e.collect()?;
        self.scale = self.e.r.quality.scale;
        if self.paused {
            // Im Hintergrund taktet die Karte herunter, diese Zeiten zählen nicht
            self.calm = 0;
        } else if self.auto_scale && self.e.applied.auto {
            self.regulate();
        }
        if !self.meter.frames.is_empty() {
            self.tell();
        }
        let halts = self.halts();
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
        let stale = {
            part!("draw");
            self.e.draw_with(swap, &Eye::default(), top)?
        };
        let all = t.elapsed().as_secs_f32() * 1000.0;
        // Lief das Bild davor nebenher, zählt seine Arbeit hier
        let [work, waited, blocked] = self.e.aside.spent;
        let here = if self.e.r.away() { 0.0 } else { self.e.gpu.waited.load(Ordering::Relaxed) as f32 / 1000.0 };
        (self.spent[1], self.spent[2]) = ((all - here).max(0.0) + work, here + waited);
        self.blocked = blocked;
        if self.e.r.away() {
            lean(&mut self.lead[1], all);
        }
        let gpu = self.e.gpu_ms();
        self.meter.push([self.real, self.spent[0], gpu]);
        self.share_out();
        {
            part!("saving");
            self.store(false);
            self.keep_prefs(false);
        }
        self.work.close();
        self.work.beside(&self.e.aside.parts);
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
            if let Err(e) = self.e.game.close_world(Halt::Stop) {
                log::error!("{e:#}");
            }
            self.e.a.saves.finish();
            if let Err(e) = self.e.game.script.settle() {
                log::warn!("store: {e:#}");
            }
        }
        let Some(p) = &self.save else { return };
        let mut w = self.e.game.world.borrow_mut();
        if !w.store_dirty || (!now && self.saved.elapsed() < Duration::from_secs(1)) {
            return;
        }
        self.saved = Instant::now();
        let r = p.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| {
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, serde_json::to_vec_pretty(&w.store)?)?;
            // Im Spiel ist in einer Sekunde wieder Gelegenheit, am Ende nicht
            if now { skald_files::replace(&tmp, p) } else { std::fs::rename(tmp, p) }
        });
        // Was nicht auf der Platte ist, bleibt vorgemerkt
        w.store_dirty = r.is_err();
        if let Some(e) = r.as_ref().err().filter(|_| !self.stuck) {
            log::warn!("The save file could not be written, it is tried again every second: {e}");
        }
        self.stuck = r.is_err();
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
        let read = std::fs::read(p).and_then(|b| Ok(serde_json::from_slice(&b)?));
        read.unwrap_or_else(|e| {
            if e.kind() != std::io::ErrorKind::NotFound {
                // Der nächste Stand überschriebe die Datei: Beiseite damit, vielleicht ist noch etwas zu retten
                let aside = p.with_extension("damaged");
                log::warn!("{} cannot be read and is kept as {}: {e}", p.display(), aside.display());
                std::fs::rename(p, aside).ok();
            }
            Default::default()
        })
    }
}

//! Einstellungen des Spielers auf Renderer und Ton anwenden, sobald sie sich ändern.
use super::Engine;
use anyhow::{Context, Result};
use skald_core::settings::{Saved, Val};

/// Was zuletzt angewandt wurde
#[derive(Default)]
pub struct Applied {
    saved: Saved,
    device: String,
    /// Aufnahmen und Dev-Modus ohne Fenster zeigen nur, was ausdrücklich gewählt ist
    pub player: bool,
    /// Die Auflösung folgt der Bildrate
    pub auto: bool,
    /// Das Fenster ist im Hintergrund und soll still sein
    pub quiet: bool,
}
impl Engine {
    /// Ab jetzt sitzt jemand davor: alles gilt, auch die Vorgaben
    pub fn play_for_someone(&mut self) {
        self.applied.player = true;
        self.obey(true);
    }
    /// Einmal je Bild. Kostet ohne Änderung einen Vergleich
    pub fn obey(&mut self, force: bool) {
        let w = self.game.world.borrow();
        let s = &w.desk.settings;
        if !force && s.saved == self.applied.saved {
            return;
        }
        let old = self.r.quality.scale;
        let mut q = s.quality();
        let (up, own) = s.upscaling();
        self.applied.auto = up.mode == "auto";
        let method = self.r.upscalers.iter().find(|u| u.id == up.name && u.missing.is_none());
        let fixed = own.or_else(|| method.or(self.r.upscalers.first())?.scale(&up.mode));
        // Automatisch: weiter von dort, wo die Bildrate zuletzt hielt. Nur eine andere Stufe fängt neu an
        let same = s.base() == base(&self.applied.saved) && !force;
        q.scale = fixed.unwrap_or(if same && self.applied.auto { old } else { q.scale });
        self.r.quality = q;
        self.r.look = s.look(!self.applied.player);
        self.r.upscaling = up;
        self.stock.share = q.memory;
        if let Some(a) = &mut self.audio {
            a.volumes(&s.volumes(), self.applied.quiet);
            a.microphone(s.get("sound.microphone").text());
            let d = s.get("sound.device");
            if d.text() != self.applied.device {
                self.applied.device = d.text().into();
                if let Err(e) = a.switch(d.text()) {
                    log::warn!("The sound output could not be changed: {e:#}");
                }
            }
        }
        self.applied.saved = s.saved.clone();
        // Neue Welten beginnen damit
        self.a.desk.settings.saved = s.saved.clone();
    }
    /// Still, solange ein anderes Fenster vorn ist
    pub fn hush(&mut self, on: bool) {
        let w = self.game.world.borrow();
        let quiet = on && !w.desk.settings.get("sound.background").on();
        if let Some(a) = &mut self.audio
            && quiet != self.applied.quiet
        {
            self.applied.quiet = quiet;
            a.volumes(&w.desk.settings.volumes(), quiet);
        }
    }
    /// Für Aufnahmen: Stufe und einzelne Optionen `schlüssel=wert`
    pub fn wear(&mut self, preset: &str, set: &[String]) -> Result<()> {
        {
            let mut w = self.game.world.borrow_mut();
            w.desk.settings.set("graphics.preset", preset.into()).map_err(anyhow::Error::msg)?;
        }
        self.choose(set)
    }
    /// Einzelne Optionen `schlüssel=wert`
    pub fn choose(&mut self, set: &[String]) -> Result<()> {
        {
            let mut w = self.game.world.borrow_mut();
            let s = &mut w.desk.settings;
            for t in set {
                let (k, v) = t.split_once('=').with_context(|| format!("--set {t}: expected key=value"))?;
                s.set(k, Val::parse(v)).map_err(anyhow::Error::msg)?;
            }
        }
        self.obey(true);
        Ok(())
    }
    /// Der Ton läuft schon auf diesem Gerät
    pub fn sounds_on(&mut self, device: &str) {
        self.applied.device = device.into();
    }
}
fn base(s: &Saved) -> &str {
    if s.preset.is_empty() { "high" } else { &s.preset }
}

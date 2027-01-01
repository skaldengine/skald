use super::Engine;
use crate::crash;
use anyhow::{Context, Result};
use skald_core::settings::{Catalog, OfScene, Saved, Settings, Val};
use skald_render::Frill;
use std::sync::Arc;

#[derive(Default)]
pub struct Applied {
    saved: Saved,
    scene: Arc<OfScene>,
    catalog: Option<Arc<Catalog>>,
    device: String,
    pub player: bool,
    pub auto: bool,
    pub quiet: bool,
    pub side: bool,
    low: bool,
}
impl Engine {
    pub fn play_for_someone(&mut self) {
        self.applied.player = true;
        self.obey(true);
    }
    pub fn obey(&mut self, force: bool) {
        let w = self.game.world.borrow();
        let s = &w.desk.settings;
        let low = crash::left_out().contains(&Frill::Quality);
        let read_again = self.applied.catalog.as_ref().is_some_and(|c| !Arc::ptr_eq(c, &s.catalog));
        let as_before = !read_again && s.scene == self.applied.scene;
        if !force && as_before && s.saved == self.applied.saved && low == self.applied.low {
            return;
        }
        let old = self.r.quality.scale;
        crash::drawn_with(s.base());
        self.applied.low = low;
        let mut q = if low { s.with_preset("low").quality() } else { s.quality() };
        let (up, own) = s.upscaling();
        self.applied.auto = up.mode == "auto";
        let method = self.r.upscalers.iter().find(|u| u.id == up.name && u.missing.is_none());
        let fixed = own.or_else(|| method.or(self.r.upscalers.first())?.scale(&up.mode));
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
        self.applied.scene = s.scene.clone();
        self.applied.catalog = Some(s.catalog.clone());
        self.a.desk.settings.take_over(&s.saved);
        self.a.desk.settings.scene = s.scene.clone();
    }
    pub fn settings(&self) -> Settings {
        let w = self.game.world.borrow();
        if w.desk.example { w.desk.settings.clone() } else { self.a.desk.settings.clone() }
    }
    pub fn drawn_in(&self) -> Option<String> {
        let now = self.a.desk.settings.get("graphics.preset");
        self.flat.is_none().then(|| if self.applied.low { "low".into() } else { now.text().into() })
    }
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
    pub fn wear(&mut self, preset: &str, set: &[String]) -> Result<()> {
        {
            let mut w = self.game.world.borrow_mut();
            w.desk.settings.set("graphics.preset", preset.into()).map_err(anyhow::Error::msg)?;
        }
        self.choose(set)
    }
    pub fn choose(&mut self, set: &[String]) -> Result<()> {
        {
            let mut w = self.game.world.borrow_mut();
            let s = &mut w.desk.settings;
            for t in set {
                let (k, v) = t.split_once('=').with_context(|| format!("--set {t}: expected key=value"))?;
                s.insist(k, Val::parse(v)).map_err(anyhow::Error::msg)?;
            }
        }
        self.obey(true);
        Ok(())
    }
    pub fn sounds_on(&mut self, device: &str) {
        self.applied.device = device.into();
    }
}
fn base(s: &Saved) -> &str {
    if s.preset.is_empty() { "high" } else { &s.preset }
}

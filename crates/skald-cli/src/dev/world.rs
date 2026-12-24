//! Die Welt nach einer Änderung neu aufbauen und bis zum selben Moment nachspielen.
use super::Dev;
use crate::{engine::idle, session::Session};
use anyhow::Result;
use skald_core::{script::Game, settings::Settings};
use std::time::Duration;

impl Dev {
    /// Szene, Figuren und Skripte neu aufbauen und dieselben Eingaben bis zum selben Moment nachspielen.
    pub(super) fn world(&mut self, s: &mut Session) -> Result<()> {
        s.e.a.reread()?;
        let same_actions = options(s)?;
        s.e.a.refresh_words()?;
        let scene = s.e.game.world.borrow().scene_name.clone();
        if self.still {
            // Der Editor führt seine Welt selbst nach
            return Ok(());
        }
        let models = s.e.a.all_models()?;
        s.e.know(&models)?;
        let skies = s.e.a.read_skies(|n| !s.e.r.skies.contains_key(n))?;
        s.e.a.upload_basics(&mut s.e.r, &models, skies)?;
        s.e.use_materials(&self.mats)?;
        if s.e.game.is_online() {
            s.e.game.script.settle()?;
            let store = s.e.game.world.borrow().store.clone();
            let g = s.e.game.again(&s.e.a, &scene, store)?;
            return s.e.replace(g);
        }
        if !same_actions {
            // Die aufgezeichneten Tasten hießen anders
            let g = fresh(s, &scene)?;
            return s.e.replace(g);
        }
        let n = s.e.game.replay.frames.len();
        let g = match s.e.game.resimulate(&s.e.a, n, Duration::from_secs(5)) {
            Ok(g) => g,
            Err(e) => {
                // Zu lang oder alte Eingaben passen nicht mehr: Szene frisch beginnen, wenn sie an sich läuft
                let g = fresh(s, &scene)?;
                if !format!("{e:#}").contains("takes longer than") {
                    return Err(e);
                }
                log::warn!("{e:#}. The scene starts from the beginning.");
                g
            }
        };
        s.e.replace(g)
    }
    /// Eine Datei aus `sims/` ist anders: weiter wie nach einem geladenen Spielstand, mit den neuen Werten
    pub(super) fn sim(&mut self, s: &mut Session) -> Result<()> {
        if self.still || s.e.game.world.borrow().sim.is_none() {
            return self.world(s);
        }
        let models = s.e.a.all_models()?;
        s.e.a.upload_basics(&mut s.e.r, &models, vec![])?;
        s.e.use_materials(&self.mats)?;
        let scene = s.e.game.world.borrow().scene_name.clone();
        let g = fresh(s, &scene)?;
        s.e.replace(g)
    }
}
/// `settings.toml` und `input.toml` des Spiels neu lesen. Rückgabe: es sind noch dieselben Handlungen
fn options(s: &mut Session) -> Result<bool> {
    let mut new = Settings::new(&s.e.a)?;
    let old = &s.e.a.desk.settings;
    new.saved = old.saved.clone();
    let same = new.actions.names() == old.actions.names();
    s.e.a.desk.settings = new;
    Ok(same)
}
/// Neues Spiel mit demselben Spielstand, eine halbe Sekunde weit gerechnet
fn fresh(s: &Session, scene: &str) -> Result<Game> {
    s.e.game.script.settle()?;
    let store = {
        let mut w = s.e.game.world.borrow_mut();
        // Eine Stadt, die Stunden gewachsen ist, fängt nicht von vorn an
        let keep = w.sim.is_some();
        let mut store = w.kept(keep);
        // Himmel und Wetter gelten so, wie sie jetzt in der Datei stehen
        if let Some(h) = store.get_mut("_here").and_then(|h| h.as_object_mut()) {
            h.retain(|k, _| !["sky", "weather", "fire"].contains(&k.as_str()));
        }
        store
    };
    let mut g = Game::new(&s.e.a, scene, store)?;
    for _ in 0..30 {
        g.tick(&s.e.a, idle(), s.e.size)?;
    }
    Ok(g)
}

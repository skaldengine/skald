use super::Dev;
use crate::{engine::idle, session::Session};
use anyhow::Result;
use skald_core::{script::Game, settings::Settings};
use std::time::Duration;

impl Dev {
    pub fn world(&mut self, s: &mut Session) -> Result<()> {
        s.e.release();
        s.e.a.reread()?;
        let same_actions = options(s)?;
        s.e.a.refresh_words()?;
        let scene = s.e.game.world.borrow().scene_name.clone();
        if self.still {
            return Ok(());
        }
        let models = s.e.a.models_for(&scene)?;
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
            let g = fresh(s, &scene)?;
            return s.e.replace(g);
        }
        let n = s.e.game.replay.frames.len();
        let g = match s.e.game.resimulate(&s.e.a, n, Duration::from_secs(5)) {
            Ok(g) => g,
            Err(e) => {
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
    pub(super) fn sim(&mut self, s: &mut Session) -> Result<()> {
        s.e.release();
        if self.still || s.e.game.world.borrow().sim.is_none() {
            return self.world(s);
        }
        let scene = s.e.game.world.borrow().scene_name.clone();
        let models = s.e.a.models_for(&scene)?;
        s.e.a.upload_basics(&mut s.e.r, &models, vec![])?;
        s.e.use_materials(&self.mats)?;
        let g = fresh(s, &scene)?;
        s.e.replace(g)
    }
}
fn options(s: &mut Session) -> Result<bool> {
    let mut new = Settings::new(&s.e.a)?;
    let old = &s.e.a.desk.settings;
    new.saved = old.saved.clone();
    let same = new.actions.names() == old.actions.names();
    s.e.a.desk.settings = new;
    Ok(same)
}
fn fresh(s: &Session, scene: &str) -> Result<Game> {
    s.e.game.script.settle()?;
    let store = {
        let mut w = s.e.game.world.borrow_mut();
        let keep = w.sim.is_some();
        let mut store = w.kept(keep);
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

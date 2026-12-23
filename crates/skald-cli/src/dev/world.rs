//! Die Welt nach einer Änderung neu aufbauen und bis zum selben Moment nachspielen.
use super::Dev;
use crate::{engine::idle, session::Session};
use anyhow::Result;
use skald_core::script::Game;
use std::time::Duration;

impl Dev {
    /// Szene, Figuren und Skripte neu aufbauen und dieselben Eingaben bis zum selben Moment nachspielen.
    pub(super) fn world(&mut self, s: &mut Session) -> Result<()> {
        s.e.a.info = s.e.a.toml("game.toml")?;
        let scene = s.e.game.world.borrow().scene_name.clone();
        if self.still {
            // Der Editor führt seine Welt selbst nach
            return Ok(());
        }
        let models = s.e.a.all_models()?;
        s.e.a.upload_basics(&mut s.e.r, &models)?;
        s.e.use_materials(&self.mats)?;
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
}
/// Neues Spiel mit demselben Spielstand, eine halbe Sekunde weit gerechnet
fn fresh(s: &Session, scene: &str) -> Result<Game> {
    let store = s.e.game.world.borrow().store.clone();
    let mut g = Game::new(&s.e.a, scene, store)?;
    for _ in 0..30 {
        g.tick(&s.e.a, idle(), s.e.size)?;
    }
    Ok(g)
}

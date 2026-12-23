//! Nachspielen: Aufzeichnungen laufen lassen, zurückspulen und nach Änderungen denselben Stand neu ausrechnen.
use super::Game;
use crate::{assets::Assets, input::Replay};
use anyhow::{Context, Result, ensure};
use std::time::{Duration, Instant};

impl Game {
    /// Aufzeichnung abspielen: liefert ein Spiel im Zustand nach `frames` Bildern.
    pub fn play(a: &Assets, r: &Replay, frames: usize) -> Result<Self> {
        let mut g = Self::start(a, Replay { frames: vec![], evals: vec![], ..r.clone() })?;
        g.follow(a, r, frames, Duration::MAX)?;
        Ok(g)
    }
    /// Die Aufzeichnung ab dem jetzigen Bild weiterspielen, bis zum Bild `to`. Nach `most` Rechenzeit ist erst einmal
    /// Schluss, der nächste Aufruf macht dort weiter. Liefert, ob das Ziel erreicht ist. Bots müssen vorher weg sein.
    pub fn follow(&mut self, a: &Assets, r: &Replay, to: usize, most: Duration) -> Result<bool> {
        let (t, to) = (Instant::now(), to.min(r.frames.len()));
        // Was damals gespeichert wurde, liegt schon auf der Platte
        let _hush = a.saves.quiet();
        for k in self.replay.frames.len()..=to {
            if t.elapsed() >= most {
                return Ok(false);
            }
            // Was schon eingespielt ist, steht in der eigenen Aufzeichnung
            let done = self.replay.evals.len();
            for e in r.evals.iter().skip(done).take_while(|e| e.0 <= k) {
                if let Err(e) = self.script.eval(&e.1) {
                    log::warn!("eval during replay: {e:#}");
                }
                self.replay.evals.push(e.clone());
            }
            if k == to {
                break;
            }
            self.tick(a, r.frames[k], [1920, 1080]).with_context(|| format!("during replay, frame {k}"))?;
            self.world.borrow_mut().audio.clear();
        }
        Ok(true)
    }
    /// Neu aufgebaut am letzten Anfang vor dem Bild `frames`: beim letzten Szenenwechsel, wenn das Ziel dahinter liegt,
    /// sonst ganz vorn. [`Self::follow`] spielt von dort weiter.
    pub fn again(&self, a: &Assets, frames: usize) -> Result<Game> {
        let (from, scene, store, settings) = if frames >= self.mark.frame {
            (self.mark.frame, &self.mark.scene, &self.mark.store, &self.mark.settings)
        } else {
            (0, &self.replay.scene, &self.replay.store, &self.replay.settings)
        };
        let mut g = Self::start(
            a,
            Replay {
                seed: self.replay.seed,
                scene: scene.clone(),
                store: store.clone(),
                settings: settings.clone(),
                actions: a.desk.settings.actions.clone(),
                ..Default::default()
            },
        )?;
        g.mark.frame = from;
        g.replay = Replay {
            frames: self.replay.frames[..from].to_vec(),
            evals: self.replay.evals.iter().filter(|e| e.0 < from).cloned().collect(),
            scene: self.replay.scene.clone(),
            store: self.replay.store.clone(),
            settings: self.replay.settings.clone(),
            ..g.replay
        };
        Ok(g)
    }
    /// Neu aufbauen und dieselben Eingaben noch einmal durchspielen, bis zum Bild `frames`. `limit`: höchste Rechenzeit.
    pub fn resimulate(&self, a: &Assets, frames: usize, limit: Duration) -> Result<Game> {
        let frames = frames.min(self.replay.frames.len());
        let mut g = self.again(a, frames)?;
        let done = g.follow(a, &self.replay, frames, limit)?;
        ensure!(done, "the replay takes longer than {:.0} s", limit.as_secs_f32());
        // Bots sind Eingaben und stecken schon in der Aufzeichnung, danach spielen sie weiter
        g.set_bot(a, self.bot.as_deref())?;
        g.world.borrow_mut().cut = true;
        Ok(g)
    }
}

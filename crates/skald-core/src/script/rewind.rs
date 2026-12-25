//! Nachspielen: Aufzeichnungen laufen lassen, zurückspulen und nach Änderungen denselben Stand neu ausrechnen.
use super::Game;
use crate::{assets::Assets, input::Replay, net::Trial, world::Goto};
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value};
use skald_work::Instant;
use std::time::Duration;

impl Game {
    /// Aufzeichnung abspielen: liefert ein Spiel im Zustand nach `frames` Bildern.
    pub fn play(a: &Assets, r: &Replay, frames: usize) -> Result<Self> {
        let mut g = Self::start(a, Replay { frames: vec![], evals: vec![], ..r.clone() })?;
        g.replay_to(a, r, frames, Duration::MAX)?;
        Ok(g)
    }
    /// Die Aufzeichnung ab dem jetzigen Bild weiterspielen, bis zum Bild `to`. Nach `most` Rechenzeit ist erst einmal
    /// Schluss, der nächste Aufruf macht dort weiter. Liefert, ob das Ziel erreicht ist. Bots müssen vorher weg sein.
    pub fn replay_to(&mut self, a: &Assets, r: &Replay, to: usize, most: Duration) -> Result<bool> {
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
            self.tick(a, r.frames[k].clone(), [1920, 1080]).with_context(|| format!("during replay, frame {k}"))?;
            self.world.borrow_mut().audio.clear();
        }
        Ok(true)
    }
    /// Neu aufgebaut am letzten Anfang vor dem Bild `frames`: beim letzten Szenenwechsel, wenn das Ziel dahinter liegt,
    /// sonst ganz vorn. [`Self::replay_to`] spielt von dort weiter.
    pub fn rebuilt_at(&self, a: &Assets, frames: usize) -> Result<Game> {
        if self.is_online() {
            anyhow::bail!("Others play along, so this game cannot go back in time. Call net.leave() first.");
        }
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
        let mut g = self.rebuilt_at(a, frames)?;
        let done = g.replay_to(a, &self.replay, frames, limit)?;
        ensure!(done, "the replay takes longer than {:.0} s", limit.as_secs_f32());
        // Bots sind Eingaben und stecken schon in der Aufzeichnung, danach spielen sie weiter
        g.set_bot(a, self.bot.as_deref())?;
        g.world.borrow_mut().cut = true;
        Ok(g)
    }
    pub fn is_online(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.borrow().is_busy())
    }
    /// Die Szene von vorn, aber mit derselben Verbindung. Wer mitspielt, bekommt sie auch von vorn
    pub fn again(&self, a: &Assets, scene: &str, store: Map<String, Value>) -> Result<Game> {
        // Erst allein: Ein Fehler im Skript soll die laufende Runde nicht stören
        let trial = self.is_online().then(Trial::begin);
        let mut g = Self::new(a, scene, store.clone())?;
        drop(trial);
        if self.is_online() {
            g.net = self.net.clone();
            g.net.iter().for_each(|n| self.script.net_remember(n));
            g.net.iter().for_each(|n| n.borrow_mut().round_again());
            g.enter(a, Goto { scene: scene.into(), seam: None, store: Some(store) })?;
            g.set_bot(a, self.bot.as_deref())?;
        }
        Ok(g)
    }
}

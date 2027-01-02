use super::Game;
use crate::{
    assets::{Assets, bring},
    input::Replay,
    net::Trial,
    world::Goto,
};
use anyhow::{Context, Result};
use serde_json::{Map, Value};
use skald_work::Instant;
use std::time::Duration;

const LONG: Duration = Duration::from_secs(1);

#[derive(Debug)]
pub struct TooLong {
    pub frames: usize,
    limit: Duration,
}
impl std::fmt::Display for TooLong {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "the replay takes longer than {:.0} s", self.limit.as_secs_f32())
    }
}
impl std::error::Error for TooLong {}

impl Game {
    pub fn play(a: &Assets, r: &Replay, frames: usize) -> Result<Self> {
        let mut g = Self::start(a, Replay { frames: vec![], evals: vec![], ..r.clone() })?;
        g.replay_to(a, r, frames, Duration::MAX)?;
        Ok(g)
    }
    pub fn replay_to(&mut self, a: &Assets, r: &Replay, to: usize, most: Duration) -> Result<bool> {
        let (t, to) = (Instant::now(), to.min(r.frames.len()));
        let _hush = (a.saves.quiet(), a.trials.quiet());
        for k in self.replay.frames.len()..=to {
            if t.elapsed() >= most {
                return Ok(false);
            }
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
    pub fn resimulate(&self, a: &Assets, frames: usize, limit: Duration) -> Result<Game> {
        let frames = frames.min(self.replay.frames.len());
        let mut g = self.rebuilt_at(a, frames)?;
        let (before, t) = (g.replay.frames.len(), Instant::now());
        let done = g.replay_to(a, &self.replay, frames, limit)?;
        let took = t.elapsed();
        let n = g.replay.frames.len() - before;
        if took >= LONG {
            log::info!("{n} frames were played again in {:.1} s", took.as_secs_f32());
        }
        if !done {
            return Err(TooLong { frames: n, limit }.into());
        }
        g.set_bot(a, self.bot.as_deref())?;
        g.world.borrow_mut().cut = true;
        Ok(g)
    }
    pub fn as_it_was(&mut self, a: &Assets, [frames, evals]: [usize; 2], limit: Duration) -> Result<Game> {
        anyhow::ensure!(
            !self.is_online() && frames <= self.replay.frames.len() && evals <= self.replay.evals.len(),
            "the game cannot go back to that moment"
        );
        let later = self.replay.evals.split_off(evals);
        let g = self.resimulate(a, frames, limit);
        self.replay.evals.extend(later);
        g
    }
    pub fn frames_to_replay(&self) -> usize {
        self.replay.frames.len().saturating_sub(self.mark.frame)
    }
    pub fn rest(&self) {
        self.net.iter().for_each(|n| n.borrow_mut().rest());
    }
    pub fn is_online(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.borrow().is_busy())
    }
    pub fn again(&self, a: &Assets, scene: &str, store: Map<String, Value>) -> Result<Game> {
        let trial = self.is_online().then(Trial::begin);
        let example = a.example_of(scene);
        if example.is_some()
            && let Err(e) = self.script.settle()
        {
            log::warn!("store: {e:#}");
        }
        let store = {
            let w = self.world.borrow();
            let mut store = w.restarted(store, example);
            bring(&mut store, if w.scene_name == scene { &w.scene.brought } else { &[] });
            store
        };
        let mut g = Self::new(a, scene, store.clone())?;
        drop(trial);
        if self.is_online() {
            g.net = self.net.clone();
            g.net.iter().for_each(|n| self.script.net_remember(n));
            g.net.iter().for_each(|n| n.borrow_mut().round_again());
            g.enter(a, Goto::restored(scene.into(), store))?;
            g.set_bot(a, self.bot.as_deref())?;
        }
        Ok(g)
    }
}

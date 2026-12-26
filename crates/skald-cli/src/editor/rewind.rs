use super::desk::Desk;
use crate::session::Session;
use anyhow::Result;
use skald_core::{
    input::{Input, Replay},
    script::Game,
};
use skald_editor::{Editor, play::Mode};
use std::time::Duration;

const SLICE: Duration = Duration::from_millis(14);

#[derive(Default)]
pub struct Rewind {
    tape: Option<Replay>,
    fresh: Option<Game>,
    to: Option<usize>,
    ends: Vec<f32>,
}

impl Desk {
    pub(super) fn rewind(&mut self, t: f32) {
        self.let_go();
        self.pause(true);
        let ed = &mut self.shell.ed;
        let (true, Some(s)) = (ed.play.on(), &mut self.game) else { return };
        (ed.play.again, ed.play.captured) = (false, false);
        let r = self.rewind.aim(s, t);
        self.tell(r);
    }
}
impl Rewind {
    fn aim(&mut self, s: &mut Session, t: f32) -> Result<()> {
        self.time(s);
        let now = s.e.game.replay.frames.len();
        let to = self.ends.partition_point(|e| *e <= t + 1e-4);
        if to == now && self.to.is_none() {
            return Ok(());
        }
        if self.tape.is_none() {
            self.tape = Some(s.e.game.replay.clone());
        }
        s.e.game.set_bot(&s.e.a, None)?;
        if self.fresh.as_ref().is_some_and(|g| g.replay.frames.len() > to) {
            self.fresh = None;
        }
        if self.fresh.is_none() && to < now {
            self.fresh = Some(s.e.game.rebuilt_at(&s.e.a, to)?);
        }
        if to >= now {
            self.fresh = None;
        }
        s.error = None;
        self.to = Some(to);
        Ok(())
    }
    fn time(&mut self, s: &Session) {
        let f = self.tape.as_ref().map_or(&s.e.game.replay.frames, |t| &t.frames);
        self.ends.truncate(f.len());
        let mut t = self.ends.last().copied().unwrap_or(0.0);
        for i in &f[self.ends.len()..] {
            t += i.dt;
            self.ends.push(t);
        }
    }
    pub(super) fn step(&mut self, s: &mut Session, ed: &mut Editor, keys: Input, single: bool) -> Result<Input> {
        self.work(s)?;
        let k = s.e.game.replay.frames.len();
        let waiting = self.to.is_some();
        let runs = !waiting && (single || ed.play.mode == Mode::Running);
        let old = self.tape.as_ref().and_then(|t| t.frames.get(k).cloned());
        let mut input = keys;
        match old {
            Some(i) if runs && (single || ed.play.again) => {
                input = i;
                let t = self.tape.as_ref().unwrap();
                for e in t.evals.iter().skip(s.e.game.replay.evals.len()).take_while(|e| e.0 <= k) {
                    s.e.game.eval(&e.1)?;
                }
            }
            _ if runs => {
                if ed.play.again {
                    (ed.play.again, ed.play.mode) = (false, Mode::Paused);
                }
                if self.tape.take().is_some() {
                    self.ends.truncate(k);
                    s.e.game.set_bot(&s.e.a, ed.bots.watch.as_deref())?;
                }
            }
            _ => {}
        }
        self.time(s);
        let p = &mut ed.play;
        let at = |k: usize| k.checked_sub(1).and_then(|k| self.ends.get(k)).copied().unwrap_or(0.0);
        (p.at, p.length) = (at(k), at(self.ends.len()));
        p.past = self.tape.is_some();
        p.winding = self.to.map(|to| {
            let g = self.fresh.as_ref().map_or(k, |g| g.replay.frames.len());
            [at(g), at(to)]
        });
        Ok(input)
    }
    fn work(&mut self, s: &mut Session) -> Result<()> {
        let (Some(to), Some(tape)) = (self.to, &self.tape) else { return Ok(()) };
        s.e.rests = false;
        let g = self.fresh.as_mut().unwrap_or(&mut s.e.game);
        let r = g.replay_to(&s.e.a, tape, to, SLICE);
        if self.fresh.is_none() {
            s.e.backlog.append(&mut s.e.game.world.borrow_mut().stamps);
        }
        if matches!(r, Ok(false)) {
            return Ok(());
        }
        self.to = None;
        if let Some(g) = self.fresh.take() {
            s.e.exchange(g)?;
        }
        s.e.game.world.borrow_mut().cut = true;
        s.error = r.err().map(|e| format!("{e:#}"));
        Ok(())
    }
}

use super::{desk::Desk, play::paused};
use anyhow::Result;
use skald_core::{
    assets::Assets,
    input::Input,
    script::{
        Game,
        debug::{Go, Held, Turn, turn},
    },
};
use skald_editor::Editor;

pub(super) fn follow(ed: &mut Editor) {
    if let Some(on) = ed.halts() {
        paused(ed, on);
    }
}

impl Desk {
    pub(super) fn is_stopped(&self) -> bool {
        self.game.as_ref().is_some_and(|s| s.e.is_stopped())
    }
    pub(super) fn go(&mut self, go: Go) {
        if let Some(s) = self.game.as_mut().filter(|s| s.e.is_stopped()) {
            s.go_on(go);
            follow(&mut self.shell.ed);
        }
    }
    pub(super) fn let_go(&mut self) {
        if let Some(s) = self.game.as_mut().filter(|s| s.e.is_stopped()) {
            s.e.release();
            self.shell.ed.debug.let_go();
        }
    }
}

#[derive(Default)]
pub struct Halt(Option<Held>);
impl Halt {
    pub fn is_on(&self) -> bool {
        self.0.is_some()
    }
    pub fn tick(&mut self, game: &mut Game, a: &Assets, keys: Input, size: [u32; 2]) -> Result<()> {
        if self.is_on() {
            return Ok(());
        }
        let t = turn(game, a, keys, size);
        self.took(t)
    }
    pub fn go(&mut self, game: &mut Game, go: Go) -> Result<()> {
        match self.0.take() {
            Some(h) => {
                let t = h.go(game, go);
                self.took(t)
            }
            None => Ok(()),
        }
    }
    pub fn finish(&mut self, game: &mut Game) {
        if let Some(h) = self.0.take()
            && let Err(e) = h.finish(game)
        {
            log::warn!("{e:#}");
        }
    }
    fn took(&mut self, t: Turn) -> Result<()> {
        match t {
            Turn::Stopped(h) => {
                self.0 = Some(h);
                Ok(())
            }
            Turn::Done(r) => r,
        }
    }
}

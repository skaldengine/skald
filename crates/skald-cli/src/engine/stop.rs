use super::Engine;
use anyhow::Result;
use skald_core::input::Input;

#[cfg(feature = "dev")]
mod with {
    use super::*;
    use skald_core::script::debug::{Go, Turn, turn};

    impl Engine {
        pub(super) fn turn(&mut self, i: Input) -> Result<()> {
            let t = turn(&mut self.game, &self.a, i, self.size);
            self.took(t)
        }
        pub fn go_on(&mut self, go: Go) -> Result<()> {
            let Some(h) = self.held.take() else { return Ok(()) };
            self.rests = false;
            let t = h.go(&mut self.game, go);
            self.took(t)
        }
        pub fn release(&mut self) {
            self.rests &= self.held.is_none();
            if let Some(h) = self.held.take()
                && let Err(e) = h.finish(&mut self.game)
            {
                log::warn!("{e:#}");
            }
        }
        fn took(&mut self, t: Turn) -> Result<()> {
            match t {
                Turn::Stopped(h) => {
                    self.held = Some(h);
                    Ok(())
                }
                Turn::Done(r) => r.and_then(|_| self.ticked()),
            }
        }
        pub fn is_stopped(&self) -> bool {
            self.held.is_some()
        }
    }
}
#[cfg(not(feature = "dev"))]
impl Engine {
    fn turn(&mut self, i: Input) -> Result<()> {
        self.game.tick(&self.a, i, self.size)?;
        self.ticked()
    }
    pub fn release(&mut self) {}
    pub fn is_stopped(&self) -> bool {
        false
    }
}
impl Engine {
    pub fn play(&mut self, i: Input) -> Result<()> {
        match self.ready(i)? {
            Some(i) => self.turn(i),
            None => Ok(()),
        }
    }
}

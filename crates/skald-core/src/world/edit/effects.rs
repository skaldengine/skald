use super::super::World;
use crate::{assets::Assets, effects::Library};
use anyhow::Result;

impl World {
    pub fn run_effects(&mut self) {
        if !self.fx.busy() {
            return;
        }
        self.follow_effects();
        if self.dt > 0.0 {
            self.step_fx();
        }
    }
    pub fn know_effects(&mut self, a: &Assets) -> Result<()> {
        let new = Library::load(a)?;
        new.fit(&self.shades.shelf)?;
        self.effects = new;
        Ok(())
    }
    pub fn renew_effect(&mut self, id: u32) -> Result<()> {
        self.stop_effect(id);
        self.start_effect(id)
    }
}

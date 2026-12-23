//! Effekte in einer Welt, die bearbeitet wird: Sie laufen, während alles andere steht, und folgen ihren Texten.
use super::super::World;
use crate::{assets::Assets, effects::Library};
use anyhow::Result;

impl World {
    /// Nach [`Self::breathe`], um dieselbe Zeit: Quellen stoßen aus, was sie sollen, und ziehen mit ihren Dingen um.
    /// Wo nichts qualmt, kostet es nichts
    pub fn run_effects(&mut self) {
        if !self.fx.busy() {
            return;
        }
        self.follow_effects();
        if self.dt > 0.0 {
            self.step_fx();
        }
    }
    /// Texte in `effects/` sind anders. Was läuft, läuft mit den neuen Werten weiter
    pub fn know_effects(&mut self, a: &Assets) -> Result<()> {
        let new = Library::load(a)?;
        new.fit(&self.shades.shelf)?;
        self.effects = new;
        Ok(())
    }
    /// Der Effekt dieses Dings beginnt von vorn
    pub fn renew_effect(&mut self, id: u32) -> Result<()> {
        self.stop_effect(id);
        self.start_effect(id)
    }
}

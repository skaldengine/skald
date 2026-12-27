#[cfg(all(test, feature = "dev"))]
mod tests;

use super::Engine;
use anyhow::Result;

impl Engine {
    pub(super) fn ready_side(&mut self) -> Result<bool> {
        let flat = self.game.world.borrow().is_flat();
        if flat {
            self.r.ready_2d()?;
            return Ok(true);
        }
        let first = !self.r.is_3d() && self.r.upscalers.is_empty();
        self.r.ready_3d()?;
        if first && self.applied.player {
            let scale = self.r.quality.scale;
            self.obey(true);
            if self.applied.auto {
                self.r.quality.scale = scale;
            }
        }
        Ok(false)
    }
}

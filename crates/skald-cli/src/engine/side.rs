#[cfg(all(test, feature = "dev"))]
mod tests;

use super::Engine;
use anyhow::Result;
use std::time::Duration;

impl Engine {
    fn is_flat(&self) -> bool {
        self.game.world.borrow().is_flat()
    }
    pub(super) fn ready_side(&mut self) -> Result<bool> {
        if self.is_flat() || self.prepares() {
            self.r.ready_2d()?;
            return Ok(true);
        }
        let first = !self.r.is_3d() && self.r.upscalers.is_empty();
        self.r.ready_3d()?;
        if first {
            self.welcome();
        }
        Ok(false)
    }
    pub fn prepares(&self) -> bool {
        self.waiting.is_some() && !self.is_flat() && (self.r.is_coming() || self.gpu.is_warming())
    }
    pub(super) fn receive_side(&mut self, limit: Duration) -> Result<bool> {
        if !self.r.is_coming() {
            return Ok(true);
        }
        let flat = self.is_flat();
        if !flat {
            self.r.hurry();
        }
        if self.r.receive(if flat { Duration::ZERO } else { limit })? {
            self.welcome();
        }
        Ok(flat || !self.r.is_coming())
    }
    fn welcome(&mut self) {
        self.applied.side = true;
        if !self.applied.player {
            return;
        }
        let scale = self.r.quality.scale;
        self.obey(true);
        if self.applied.auto {
            self.r.quality.scale = scale;
        }
    }
}

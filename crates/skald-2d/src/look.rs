//! `[canvas.look]`: Entwickeln des fertigen Bildes, vom Überstrahlen bis zur Vignette.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LookDesc {
    pub exposure: f32,
    pub contrast: f32,
    pub saturation: f32,
    /// Farbstich der dunklen und der hellen Stellen
    pub shadows: [f32; 3],
    pub lights: [f32; 3],
    /// Wie weit Helles in seine Umgebung strahlt, und ab welcher Helligkeit
    pub bloom: f32,
    pub bloom_from: f32,
    pub vignette: f32,
    pub grain: f32,
    /// Farbsäume am Rand
    pub fringe: f32,
}
impl Default for LookDesc {
    fn default() -> Self {
        Self {
            exposure: 1.0,
            contrast: 1.0,
            saturation: 1.0,
            shadows: [1.0; 3],
            lights: [1.0; 3],
            bloom: 0.5,
            bloom_from: 0.8,
            vignette: 0.25,
            grain: 0.0,
            fringe: 0.0,
        }
    }
}
impl LookDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(self.exposure > 0.0, "canvas.look.exposure has to be larger than 0");
        ensure!((0.2..=3.0).contains(&self.contrast), "canvas.look.contrast goes from 0.2 to 3");
        ensure!((0.0..=3.0).contains(&self.saturation), "canvas.look.saturation goes from 0 to 3");
        Ok(())
    }
}

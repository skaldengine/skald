use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PlaneDesc {
    pub speed: f32,
    pub stall: f32,
    pub accel: f32,
    pub glide: f32,
    pub load: f32,
    pub roll: f32,
    pub steady: f32,
    pub spool: f32,
}
impl Default for PlaneDesc {
    fn default() -> Self {
        Self { speed: 60.0, stall: 22.0, accel: 5.0, glide: 10.0, load: 4.0, roll: 110.0, steady: 0.5, spool: 0.8 }
    }
}
impl PlaneDesc {
    pub fn check(&self) -> Result<()> {
        let all = [self.speed, self.stall, self.accel, self.glide, self.load, self.roll, self.steady, self.spool];
        ensure!(all.iter().all(|v| v.is_finite()), "plane: every value has to be an ordinary number");
        ensure!(self.stall > 1.0, "plane: stall must be above 1 m/s, the lowest speed at which the wings carry");
        ensure!(self.speed > self.stall * 1.2, "plane: speed must be at least 1.2 times stall, or it never takes off");
        ensure!(self.glide >= 1.0, "plane: glide must be at least 1, a real aeroplane has 8 to 15");
        ensure!(self.accel >= 0.0 && self.load >= 1.0, "plane: accel must not be negative and load at least 1");
        Ok(())
    }
}

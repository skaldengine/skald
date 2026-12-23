//! `plane` eines Dings: wie es fliegt.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

/// `plane` eines Dings: Flügel und ein Triebwerk für einen losen Körper oder ein Boot. Vorn ist −z. Alles steht so da,
/// wie es in einem Prospekt stünde, die Beiwerte rechnet die Engine daraus aus.
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PlaneDesc {
    /// Schnellste Fahrt geradeaus, m/s
    pub speed: f32,
    /// Langsamste, bei der die Flügel noch tragen, m/s
    pub stall: f32,
    /// Beschleunigung bei vollem Schub aus dem Stand, m/s². 0 = Segelflugzeug
    pub accel: f32,
    /// So viele Meter weit gleitet es ohne Schub je Meter Höhe
    pub glide: f32,
    /// Größte Last, wenn man ganz zieht, in g
    pub load: f32,
    /// Grad je Sekunde um die Längsachse
    pub roll: f32,
    /// 0 = lässt sich in alles bringen und bleibt, wie es liegt, 1 = legt sich von selbst gerade und reißt nie ab
    pub steady: f32,
    /// Sekunden, bis das Triebwerk tut, was der Hebel sagt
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

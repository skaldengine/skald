//! `[lean]`: Was auf einer Spur fährt und sich in die Kurve legt.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LeanDesc {
    /// Größte Schräglage in Grad. Etwas darüber setzen die Rasten auf
    pub most: f32,
    /// So schnell legt der Fahrer es um, Grad je Sekunde
    pub quick: f32,
    /// Anteil des Fahrers am ganzen Gewicht, und so weit hängt er sich in der Kurve zur Seite, m
    pub rider: f32,
    pub reach: f32,
    /// Ab diesem Aufprall fliegt er ab, m/s. 0 = nie
    pub throws: f32,
}
impl Default for LeanDesc {
    fn default() -> Self {
        Self { most: 48.0, quick: 150.0, rider: 0.0, reach: 0.0, throws: 0.0 }
    }
}
impl LeanDesc {
    pub(super) fn check(&self) -> Result<()> {
        ensure!((5.0..=65.0).contains(&self.most), "lean.most is in degrees, 5 to 65");
        ensure!(self.quick >= 10.0, "lean.quick is in degrees per second and has to be at least 10");
        ensure!((0.0..=0.95).contains(&self.rider), "lean.rider is the share of the rider in the mass, 0 to 0.95");
        ensure!((0.0..=0.5).contains(&self.reach), "lean.reach is in metres, 0 to 0.5");
        ensure!(self.throws >= 0.0, "lean.throws is the speed of a crash in m/s, 0 = never");
        Ok(())
    }
}

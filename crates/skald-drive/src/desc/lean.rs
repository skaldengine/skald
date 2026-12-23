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
}
impl Default for LeanDesc {
    fn default() -> Self {
        Self { most: 48.0, quick: 150.0 }
    }
}
impl LeanDesc {
    pub(super) fn check(&self) -> Result<()> {
        ensure!((5.0..=65.0).contains(&self.most), "lean.most is in degrees, 5 to 65");
        ensure!(self.quick >= 10.0, "lean.quick is in degrees per second and has to be at least 10");
        Ok(())
    }
}

//! `[engine]` und `[gearbox]`.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

pub const SOUNDS: [&str; 15] =
    ["i3", "i4", "i5", "i6", "f4", "f6", "v6", "v8", "v8flat", "v10", "v12", "diesel", "kart", "electric", "none"];
/// So schnell dreht keine Maschine, aber Beine, U/min
const LEGS: f32 = 250.0;

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TurboDesc {
    /// So viel vom Moment braucht Ladedruck
    pub share: f32,
    /// Ab dieser Drehzahl baut er sich auf
    pub from: f32,
    /// Sekunden
    pub lag: f32,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EngineDesc {
    pub torque: Vec<[f32; 2]>,
    pub idle: f32,
    pub limit: f32,
    pub inertia: f32,
    /// Schleppmoment an der Höchstdrehzahl, Nm
    pub drag: f32,
    #[serde(default)]
    pub turbo: Option<TurboDesc>,
    #[serde(default)]
    pub electric: bool,
    pub sound: String,
    #[serde(default = "half")]
    pub loud: f32,
    #[serde(default = "half")]
    pub rough: f32,
}
fn half() -> f32 {
    0.5
}
impl EngineDesc {
    pub(super) fn check(&self) -> Result<()> {
        ensure!(self.torque.len() >= 2, "engine.torque needs at least two points [rpm, Nm]");
        ensure!(self.torque.windows(2).all(|w| w[0][0] < w[1][0]), "engine.torque: the rpm have to rise");
        ensure!(self.inertia > 0.0, "engine.inertia has to be above 0");
        ensure!(
            self.idle >= 0.0 && self.limit > self.idle,
            "engine.limit has to be above engine.idle, and that 0 or above"
        );
        ensure!(self.limit <= 1.0e5, "engine.limit is in turns a minute, at most 100000");
        ensure!(self.peak() > 0.0, "engine.torque needs at least one point above 0 Nm");
        ensure!(self.drag >= 0.0, "engine.drag is in Nm and has to be 0 or above");
        if let Some(t) = &self.turbo {
            ensure!((0.0..=1.0).contains(&t.share), "engine.turbo.share is a share of the torque, 0 to 1");
            ensure!(t.from > 0.0 && t.lag >= 0.0, "engine.turbo: from has to be above 0 and lag 0 or above");
        }
        ensure!(
            SOUNDS.contains(&self.sound.as_str()),
            "engine.sound '{}' does not exist. Allowed: {}",
            self.sound,
            SOUNDS.join(", ")
        );
        Ok(())
    }
    /// Wird es getreten statt von einer Maschine bewegt?
    pub fn muscle(&self) -> bool {
        self.electric && self.limit <= LEGS
    }
    /// Größtes Moment
    pub fn peak(&self) -> f32 {
        self.torque.iter().fold(0.0, |m, t| m.max(t[1]))
    }
    /// Größte Leistung in W und ihre Drehzahl
    pub fn power(&self) -> (f32, f32) {
        let at = |rpm: f32| crate::along(&self.torque, rpm) * rpm * std::f32::consts::TAU / 60.0;
        let step = (self.limit / 40.0).min(50.0);
        let n = (self.limit / step) as usize;
        (0..=n).map(|k| k as f32 * step).fold((0.0, 0.0), |m, r| if at(r) > m.0 { (at(r), r) } else { m })
    }
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Shift {
    Manual,
    Auto,
    Dual,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GearDesc {
    pub gears: Vec<f32>,
    #[serde(rename = "final")]
    pub last: f32,
    pub reverse: f32,
    pub shift: f32,
    pub kind: Shift,
    pub efficiency: f32,
}
impl GearDesc {
    pub(super) fn check(&self) -> Result<()> {
        ensure!(!self.gears.is_empty(), "gearbox.gears needs at least one ratio");
        ensure!(self.gears.windows(2).all(|w| w[0] > w[1]), "gearbox.gears have to fall, first gear first");
        ensure!(self.gears.iter().all(|g| *g > 0.0), "gearbox.gears have to be above 0");
        ensure!(self.last > 0.0, "gearbox.final has to be above 0");
        ensure!(
            self.reverse > 0.0,
            "gearbox.reverse has to be above 0, the engine knows by itself that it is backwards"
        );
        ensure!(self.efficiency > 0.0 && self.efficiency <= 1.0, "gearbox.efficiency is above 0 and at most 1");
        ensure!(self.shift >= 0.0, "gearbox.shift is in seconds, 0 or above");
        Ok(())
    }
    /// Übersetzung vom Motor zum Rad, rückwärts negativ, im Leerlauf 0
    pub fn ratio(&self, gear: i32) -> f32 {
        match gear {
            0 => 0.0,
            g if g < 0 => -self.reverse * self.last,
            g => self.gears[(g as usize - 1).min(self.gears.len() - 1)] * self.last,
        }
    }
}

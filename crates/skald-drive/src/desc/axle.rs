//! `[front]`, `[rear]` und `[steering]`: Räder, Federn, Lenkung.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AxleDesc {
    /// Spurweite
    pub track: f32,
    pub radius: f32,
    pub width: f32,
    pub wheel_mass: f32,
    #[serde(default)]
    pub wheel: String,
    #[serde(default)]
    pub caliper: String,
    pub tyre: String,
    /// N/mm am Rad
    pub spring: f32,
    /// Druck und Zug, 1 = kritisch
    pub damping: [f32; 2],
    pub bar: f32,
    /// Ein und aus, Meter vom Stand aus
    pub travel: [f32; 2],
    pub camber: f32,
    pub toe: f32,
    pub gain: f32,
    pub roll_centre: f32,
    pub anti: f32,
}
impl AxleDesc {
    pub(super) fn check(&self, n: &str) -> Result<()> {
        ensure!(
            self.radius > 0.05 && self.track > 0.01 && self.width > 0.02,
            "{n}: radius, width and track are metres"
        );
        ensure!(self.wheel_mass > 0.5, "{n}.wheel_mass is in kg and has to be above 0.5");
        ensure!(self.spring > 0.5, "{n}.spring is in N/mm and has to be above 0.5");
        ensure!(self.travel.iter().all(|t| *t > 0.003), "{n}.travel is [in, out] in metres, both above 0.003");
        ensure!(self.damping.iter().all(|d| *d >= 0.0), "{n}.damping is [in, out], both 0 or above");
        ensure!(self.bar >= 0.0, "{n}.bar has to be 0 or above");
        Ok(())
    }
}
impl SteerDesc {
    pub(super) fn check(&self) -> Result<()> {
        ensure!(self.lock > 0.0 && self.lock < 85.0, "steering.lock is in degrees, above 0 and below 85");
        ensure!(self.turns > 0.0, "steering.turns has to be above 0");
        Ok(())
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SteerDesc {
    /// Grad am Rad
    pub lock: f32,
    pub ackermann: f32,
    pub caster: f32,
    /// So weit steht die Mitte des Reifens neben der Lenkachse, m. Mit Nachlauf hebt Lenken das innere Hinterrad
    #[serde(default)]
    pub scrub: f32,
    /// Umdrehungen des Lenkrads von Anschlag zu Anschlag
    pub turns: f32,
}

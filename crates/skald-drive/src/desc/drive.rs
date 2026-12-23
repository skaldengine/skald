//! `[drive]`, `[brakes]` und `[aero]`.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    Front,
    Rear,
    All,
}
/// Sperre eines Differenzials: Anteil des Moments, der beide Seiten bindet, unter Zug und Schub, dazu fest in Nm
#[derive(Clone, Copy, Default, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LockDesc {
    pub power: f32,
    pub coast: f32,
    pub preload: f32,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DriveDesc {
    pub layout: Layout,
    /// Anteil der Vorderachse bei `all`
    pub split: f32,
    #[serde(default)]
    pub front: LockDesc,
    #[serde(default)]
    pub rear: LockDesc,
    #[serde(default)]
    pub centre: LockDesc,
}
impl DriveDesc {
    pub(super) fn check(&self) -> Result<()> {
        ensure!((0.0..=1.0).contains(&self.split), "drive.split is the share of the front axle, 0 to 1");
        for (n, l) in [("front", &self.front), ("rear", &self.rear), ("centre", &self.centre)] {
            ensure!(
                l.power >= 0.0 && l.coast >= 0.0 && l.preload >= 0.0,
                "drive.{n}: power, coast and preload have to be 0 or above"
            );
        }
        Ok(())
    }
    /// Anteil der Vorderachse
    pub fn share(&self) -> f32 {
        match self.layout {
            Layout::Front => 1.0,
            Layout::Rear => 0.0,
            Layout::All => self.split,
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BrakeDesc {
    /// Nm aller Räder zusammen
    pub torque: f32,
    pub balance: f32,
    pub hand: f32,
    pub abs: bool,
}
impl BrakeDesc {
    pub(super) fn check(&self) -> Result<()> {
        ensure!(self.torque >= 0.0 && self.hand >= 0.0, "brakes.torque and brakes.hand are in Nm, 0 or above");
        ensure!((0.0..=1.0).contains(&self.balance), "brakes.balance is the share of the front axle, 0 to 1");
        Ok(())
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AeroDesc {
    /// Beiwert mal Fläche, m²
    pub drag: f32,
    pub front: f32,
    pub rear: f32,
    pub draft: f32,
}

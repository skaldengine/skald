use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AxleDesc {
    pub track: f32,
    pub radius: f32,
    pub width: f32,
    pub wheel_mass: f32,
    #[serde(default)]
    pub wheel: String,
    #[serde(default)]
    pub wheel_left: String,
    #[serde(default)]
    pub caliper: String,
    #[serde(default)]
    pub caliper_left: String,
    pub tyre: String,
    pub spring: f32,
    pub damping: [f32; 2],
    pub bar: f32,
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
        for (key, right, left) in
            [("wheel", &self.wheel, &self.wheel_left), ("caliper", &self.caliper, &self.caliper_left)]
        {
            ensure!(
                left.is_empty() || !right.is_empty(),
                "{n}.{key}_left is the model of the left side only, name the one of the right side as {n}.{key}"
            );
        }
        Ok(())
    }
    pub fn has_left(&self) -> bool {
        !self.wheel_left.is_empty() || !self.caliper_left.is_empty()
    }
    pub fn turns_over(&self, wheel: bool) -> bool {
        if wheel { self.wheel_left.is_empty() } else { self.caliper_left.is_empty() }
    }
    pub fn shown(&self, wheel: bool, left: bool) -> &String {
        match (wheel, left && !self.turns_over(wheel)) {
            (true, false) => &self.wheel,
            (true, true) => &self.wheel_left,
            (false, false) => &self.caliper,
            (false, true) => &self.caliper_left,
        }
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
    pub lock: f32,
    pub ackermann: f32,
    pub caster: f32,
    #[serde(default)]
    pub scrub: f32,
    pub turns: f32,
}

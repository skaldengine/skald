use anyhow::{Result, ensure};
use glam::Vec3;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum Moment {
    At(f32),
    Mark(String),
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Lead {
    A,
    B,
    Both,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Who {
    A,
    B,
}
impl Who {
    pub fn is_a(self) -> bool {
        self == Self::A
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Grab {
    pub who: Who,
    pub hand: String,
    pub on: String,
    #[serde(default)]
    pub at: Vec3,
    pub from: Option<Moment>,
    pub to: Option<Moment>,
}
impl Grab {
    pub fn hand(&self) -> usize {
        (self.hand == "hand_r") as usize
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairDesc {
    pub(super) a: String,
    pub(super) b: Option<String>,
    #[serde(default = "ahead")]
    pub(super) at: Vec3,
    #[serde(default = "half")]
    pub(super) yaw: f32,
    #[serde(default = "soon")]
    pub(super) meet: Moment,
    pub(super) after: Option<Moment>,
    #[serde(default = "lead")]
    pub(super) lead: Lead,
    #[serde(default = "yes")]
    pub(super) stay: bool,
    #[serde(default = "most")]
    pub(super) most: f32,
    #[serde(default)]
    pub(super) hold: Vec<Grab>,
}
impl PairDesc {
    pub(super) fn check(&self) -> Result<()> {
        ensure!(self.most >= 0.0, "most is a distance in metres and cannot be negative");
        for g in &self.hold {
            let ok = ["hand_l", "hand_r"].contains(&g.hand.as_str());
            ensure!(ok, "hold: hand is \"hand_l\" or \"hand_r\", not {:?}", g.hand);
        }
        Ok(())
    }
}
fn ahead() -> Vec3 {
    Vec3::NEG_Z
}
fn half() -> f32 {
    180.0
}
fn soon() -> Moment {
    Moment::At(0.25)
}
fn lead() -> Lead {
    Lead::B
}
fn yes() -> bool {
    true
}
fn most() -> f32 {
    1.5
}

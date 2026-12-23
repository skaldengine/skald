//! `pairs/<name>.toml`, eine Tabelle je Paar.
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::Deserialize;

/// Sekunde oder Name eines Ereignisses der Animation von a
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum Moment {
    At(f32),
    Mark(String),
}
/// Wer bleibt, wo er ist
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
/// Eine Hand, die am anderen liegen bleibt
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Grab {
    pub who: Who,
    pub hand: String,
    /// Knochen des anderen
    pub on: String,
    #[serde(default)]
    pub at: Vec3,
    /// Von wann bis wann. Ohne: vom Treffen bis zum Ende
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
    /// Platz und Drehung von b in den Achsen von a, bei 1,80 m
    #[serde(default = "ahead")]
    pub(super) at: Vec3,
    #[serde(default = "half")]
    pub(super) yaw: f32,
    #[serde(default = "soon")]
    pub(super) meet: Moment,
    /// Erst hier beginnt b, bis dahin steht sie, wie sie stand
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

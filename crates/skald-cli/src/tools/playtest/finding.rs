use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Crash,
    ScriptError,
    FellOut,
    Softlock,
    NoControl,
    Unreachable,
    NoAnswer,
    Stuck,
    UnfairHit,
    CameraInWall,
    TooHard,
    TooLong,
    Quiet,
}
impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Crash => "The game crashed",
            Self::ScriptError => "A script stopped with an error",
            Self::FellOut => "The hero fell out of the level",
            Self::Softlock => "No way on from here",
            Self::NoControl => "No button does anything",
            Self::Unreachable => "A goal cannot be reached",
            Self::NoAnswer => "A goal does not react",
            Self::Stuck => "The hero is stuck",
            Self::UnfairHit => "Hit from outside the picture",
            Self::CameraInWall => "The camera is inside a wall",
            Self::TooHard => "Dies here again and again",
            Self::TooLong => "A section takes too long",
            Self::Quiet => "Nothing happens for a long time",
        }
    }
    pub fn weight(self) -> u8 {
        match self {
            Self::Crash | Self::ScriptError | Self::FellOut | Self::Softlock | Self::NoControl | Self::Unreachable => 3,
            Self::NoAnswer | Self::Stuck | Self::UnfairHit | Self::CameraInWall | Self::TooHard => 2,
            Self::TooLong | Self::Quiet => 1,
        }
    }
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Finding {
    pub kind: Kind,
    pub scene: String,
    pub at: Vec3,
    pub hero: Vec3,
    pub text: String,
    pub frame: usize,
    pub show: usize,
    pub t: f32,
    pub about: String,
}
impl Finding {
    pub fn same(&self, o: &Finding) -> bool {
        let near = match self.kind {
            Kind::Crash | Kind::ScriptError | Kind::Unreachable | Kind::NoAnswer | Kind::TooLong => f32::MAX,
            Kind::Quiet | Kind::TooHard => 12.0,
            Kind::Softlock | Kind::FellOut => 6.0,
            _ => 3.0,
        };
        self.kind == o.kind && self.scene == o.scene && self.about == o.about && self.at.distance(o.at) < near
    }
}

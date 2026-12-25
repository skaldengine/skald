use super::{Feed, Speakers, Voice};
use crate::dsp::{Hall, Shape, Squeeze};
use glam::Vec3;
use serde::{Deserialize, Serialize};

pub const ECHOES: usize = 6;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tap {
    pub delay: f32,
    pub gain: f32,
    pub clear: f32,
    pub dir: Vec3,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    pub gain: f32,
    pub pitch: f32,
    pub bands: [f32; 3],
    pub dir: Vec3,
    pub spread: f32,
    pub send: [f32; 3],
    pub fine: bool,
    pub taps: [Tap; ECHOES],
}
impl Params {
    pub fn whole(&self) -> bool {
        let taps = self.taps.iter().map(|t| t.delay + t.gain + t.clear + t.dir.element_sum()).sum::<f32>();
        let bands = self.bands.iter().chain(&self.send).sum::<f32>();
        (self.gain + self.pitch + self.spread + self.dir.element_sum() + bands + taps).is_finite()
    }
}
impl Default for Params {
    fn default() -> Self {
        Self {
            gain: 1.0,
            pitch: 1.0,
            bands: [1.0; 3],
            dir: Vec3::NEG_Z,
            spread: 0.0,
            send: [0.0; 3],
            fine: true,
            taps: Default::default(),
        }
    }
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EqDesc {
    pub kind: Shape,
    pub hz: f32,
    #[serde(default)]
    pub db: f32,
    #[serde(default = "flat")]
    pub q: f32,
}
fn flat() -> f32 {
    0.707
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DuckDesc {
    pub by: usize,
    pub amount: f32,
    pub over: f32,
    pub attack: f32,
    pub release: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BusDesc {
    pub name: String,
    pub parent: usize,
    pub gain: f32,
    pub eq: Vec<EqDesc>,
    pub squeeze: Option<Squeeze>,
    pub duck: Vec<DuckDesc>,
}
pub const MASTER: usize = 0;
pub const SPACE: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BusSet {
    pub gain: f32,
    pub cutoff: f32,
}
impl Default for BusSet {
    fn default() -> Self {
        Self { gain: 1.0, cutoff: 20000.0 }
    }
}
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Grid {
    Now,
    Beat,
    #[default]
    Bar,
    End,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LayerDesc {
    pub gain: f32,
    pub fade: [f32; 4],
}
#[derive(Clone, Debug, PartialEq)]
pub struct PartDesc {
    pub bars: u32,
    pub next: usize,
    pub layers: Vec<LayerDesc>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ScoreDesc {
    pub bpm: f64,
    pub beats: u32,
    pub gain: f32,
    pub parts: Vec<PartDesc>,
}
pub enum Tune {
    Load(Box<ScoreDesc>, f32),
    Arm(usize, Vec<Feed>),
    Go(usize, Grid, f32),
    Level(f32),
    Sting(Box<Feed>, Grid, f32),
    Stop(f32),
}
pub enum Msg {
    Start(Box<Voice>),
    Set(u32, Params),
    Shape(u32, [f32; 4]),
    Stop(u32, f32),
    Buses(Vec<BusDesc>),
    Bus(usize, BusSet),
    Space(SpaceSet),
    Music(Tune),
    Volume(f32, f32),
    Master(f32, Option<f32>),
    Speakers(Speakers),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceSet {
    pub hall: Hall,
    pub cut: bool,
}
pub enum Back {
    Done(Box<Voice>),
    Used(usize),
    Feeds(Vec<Feed>),
    Feed(Box<Feed>),
    Score(Box<ScoreDesc>),
    Buses(Vec<BusDesc>),
}

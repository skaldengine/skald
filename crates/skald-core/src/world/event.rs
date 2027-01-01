use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_sound::mixer::Grid;

#[derive(Clone, Debug)]
pub enum Event {
    Anim { entity: u32, name: String, value: f32 },
    Done { entity: u32, clip: String },
    Hit { entity: u32, target: u32, key: u32, pos: Vec3, dir: Vec3 },
    Step { entity: u32, pos: Vec3, force: f32, on: u32 },
    Note { kind: &'static str, who: u32, by: u32, pos: Vec3, name: String, value: f32 },
    Language { now: String },
    Splash { entity: u32, pos: Vec3, speed: f32, size: f32 },
    Tape { name: String, data: serde_json::Value },
    Setting { key: String },
    Traverse { entity: u32, what: &'static str, value: f32, speed: f32 },
    Pair { name: String, a: u32, b: u32, what: &'static str },
    Say { entity: u32, sound: String, text: String, secs: f32 },
    Zone { name: String, here: bool },
    Region { name: String, here: bool, view: usize },
    Sim { kind: String, id: u64, pos: Vec3, name: String, count: u32 },
    Refused { what: String, why: String },
    Stir(super::Stir),
    Lightning { pos: Vec3, distance: f32, ground: bool },
    Thunder { pos: Vec3, distance: f32, volume: f32 },
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ring {
    pub pos: Option<Vec3>,
    #[serde(skip_deserializing)]
    pub on: Option<u32>,
    pub path: Vec<Vec3>,
    pub vol: Option<f32>,
    pub pitch: Option<f32>,
    pub range: Option<f32>,
    pub size: Option<f32>,
    pub least: Option<f32>,
    pub outside: bool,
    pub bus: Option<String>,
    pub priority: Option<f32>,
    pub values: Option<[f32; 4]>,
    pub delay: f32,
}
impl Ring {
    pub fn is_whole(&self) -> bool {
        let one = [self.vol, self.pitch, self.range, self.size, self.least, self.priority, Some(self.delay)];
        one.into_iter().flatten().chain(self.values.into_iter().flatten()).all(f32::is_finite)
            && self.pos.iter().chain(&self.path).all(|p| p.is_finite())
    }
    pub fn at(pos: Vec3, vol: f32, pitch: f32, range: f32) -> Self {
        Self { pos: Some(pos), vol: Some(vol), pitch: Some(pitch), range: Some(range), ..Default::default() }
    }
}
#[derive(Clone, Debug, Serialize)]
pub enum AudioCmd {
    Play { name: String, how: Ring },
    Loop { key: String, name: String, vol: f32, fade: f32, how: Ring },
    Hit { what: String, surface: String, force: f32, how: Ring },
    Snapshot { name: String, weight: f32, fade: Option<f32> },
    Value { name: String, value: f32 },
    Music(Tune),
    Voice { file: std::path::PathBuf, pos: Option<Vec3>, vol: f32 },
    VoiceStop,
    FilmStop { name: String, fade: f32 },
    Pass { shift: Vec3, ids: Vec<(u32, u32)> },
    Cut { loaded: bool },
    StopAll { fade: f32 },
}
#[derive(Clone, Debug, Serialize)]
pub enum Tune {
    Play { name: String, fade: f32, part: Option<String> },
    Part { name: String, at: Grid, fade: f32 },
    Level(f32),
    Sting(String),
    Stop { fade: f32 },
}

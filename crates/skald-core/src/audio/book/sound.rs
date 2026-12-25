use anyhow::{Result, ensure};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SoundRule {
    pub files: Vec<String>,
    pub volume: f32,
    pub vary: f32,
    pub pitch: f32,
    pub vary_pitch: f32,
    pub bus: Option<String>,
    pub size: Option<f32>,
    pub range: Option<f32>,
    pub priority: f32,
    pub max: usize,
    pub every: f32,
    pub doppler: f32,
    pub space: f32,
    pub values: [f32; 4],
    pub by: Vec<Follow>,
}
impl Default for SoundRule {
    fn default() -> Self {
        Self {
            files: vec![],
            volume: 0.0,
            vary: 0.0,
            pitch: 1.0,
            vary_pitch: 0.0,
            bus: None,
            size: None,
            range: None,
            priority: 50.0,
            max: 12,
            every: 0.0,
            doppler: 1.0,
            space: 1.0,
            values: skald_sound::synth::START,
            by: vec![],
        }
    }
}
impl SoundRule {
    pub(super) fn check(&self) -> Result<()> {
        ensure!(self.max > 0, "max must be at least 1");
        ensure!(self.pitch > 0.0, "pitch must be greater than 0");
        ensure!(self.size.is_none_or(|s| s > 0.0), "size must be greater than 0");
        ensure!(self.range.is_none_or(|s| s > 0.0), "range must be greater than 0");
        Ok(())
    }
}
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Follow {
    pub value: String,
    pub to: Target,
    #[serde(default = "whole")]
    pub from: [f32; 2],
    pub range: [f32; 2],
}
fn whole() -> [f32; 2] {
    [0.0, 1.0]
}
impl Follow {
    pub fn at(&self, x: f32) -> f32 {
        let d = self.from[1] - self.from[0];
        let k =
            if d.abs() < 1e-6 { (x >= self.from[0]) as u8 as f32 } else { ((x - self.from[0]) / d).clamp(0.0, 1.0) };
        self.range[0] + (self.range[1] - self.range[0]) * k
    }
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Volume,
    Pitch,
    Power,
    Tone,
    Grain,
    Own,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    pub sound: String,
    #[serde(default)]
    pub volume: f32,
    #[serde(default = "one")]
    pub pitch: f32,
    #[serde(default = "whole")]
    pub force: [f32; 2],
}
fn one() -> f32 {
    1.0
}

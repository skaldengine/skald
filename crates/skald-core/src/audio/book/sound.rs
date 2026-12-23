//! `[sound]` und `[[pair]]`: Regeln für einzelne Klänge und für das, was beim Auftreffen klingt.
use anyhow::{Result, ensure};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SoundRule {
    /// Dateien, zwischen denen gewechselt wird. Ohne Angabe die mit dem Namen dieses Klangs
    pub files: Vec<String>,
    pub volume: f32,
    /// Zufällig so viele dB leiser oder lauter
    pub vary: f32,
    pub pitch: f32,
    /// Zufällig um diesen Anteil höher oder tiefer, 0.05 = 5 %
    pub vary_pitch: f32,
    pub bus: Option<String>,
    /// Größe der Quelle in Metern: Bis dahin bleibt sie gleich laut, danach halbiert jede Verdopplung den Pegel
    pub size: Option<f32>,
    /// Ab hier ist nichts mehr zu hören
    pub range: Option<f32>,
    /// 0 bis 100. Wer bei zu vielen Klängen bleibt
    pub priority: f32,
    /// Höchstens so viele zugleich
    pub max: usize,
    /// Mindestens so viele Sekunden zwischen zweien
    pub every: f32,
    pub doppler: f32,
    /// Hört man Echos und Hall davon?
    pub space: f32,
    /// Werte eines gerechneten Klangs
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
/// Ein Wert des Spiels (`audio:set`) verändert den Klang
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
    /// In dB
    Volume,
    Pitch,
    /// Werte eines gerechneten Klangs
    Power,
    Tone,
    Grain,
    Own,
}
/// Eine Schicht des Klangs, wenn zwei Dinge aufeinandertreffen
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    pub sound: String,
    #[serde(default)]
    pub volume: f32,
    #[serde(default = "one")]
    pub pitch: f32,
    /// Nur bei dieser Wucht, 0..1
    #[serde(default = "whole")]
    pub force: [f32; 2],
}
fn one() -> f32 {
    1.0
}

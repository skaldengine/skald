//! `music/<name>.toml`: ein Musikstück aus Teilen, Spuren und kurzen Motiven.
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use skald_sound::{
    gain,
    mixer::{Grid, LayerDesc, PartDesc, ScoreDesc},
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Music {
    pub bpm: f64,
    #[serde(default = "four")]
    pub beats: u32,
    #[serde(default)]
    pub volume: f32,
    /// Teil, mit dem es beginnt
    pub start: String,
    pub part: BTreeMap<String, PartToml>,
    #[serde(default)]
    pub sting: BTreeMap<String, Sting>,
}
fn four() -> u32 {
    4
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartToml {
    pub bars: u32,
    /// Was danach kommt. Ohne Angabe er selbst
    pub next: Option<String>,
    pub track: Vec<Track>,
}
/// Eine Spur. Sie ist zu hören, solange die Spannung zwischen ihren vier Werten liegt
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub sound: String,
    #[serde(default)]
    pub volume: f32,
    /// Kommt zwischen diesen beiden
    #[serde(default = "always")]
    pub rise: [f32; 2],
    /// Geht zwischen diesen beiden
    #[serde(default = "never")]
    pub fall: [f32; 2],
}
fn always() -> [f32; 2] {
    [-1.0, -1.0]
}
fn never() -> [f32; 2] {
    [2.0, 2.0]
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sting {
    pub sound: String,
    #[serde(default)]
    pub volume: f32,
    #[serde(default)]
    pub at: Grid,
}
impl Music {
    pub(super) fn check(&self) -> Result<()> {
        ensure!(self.bpm > 10.0 && self.bpm < 999.0, "bpm must be between 10 and 999");
        ensure!(self.beats > 0, "beats must be at least 1");
        self.index(&self.start).context("start")?;
        for (n, p) in &self.part {
            ensure!(p.bars > 0, "[part.{n}]: bars must be at least 1");
            ensure!(!p.track.is_empty(), "[part.{n}] needs at least one [[part.{n}.track]]");
            if let Some(x) = &p.next {
                self.index(x).with_context(|| format!("[part.{n}] next"))?;
            }
        }
        Ok(())
    }
    pub fn index(&self, n: &str) -> Result<usize> {
        self.part.keys().position(|k| k == n).with_context(|| {
            let have: Vec<_> = self.part.keys().map(|s| s.as_str()).collect();
            format!("there is no part '{n}'. Available: {}", have.join(", "))
        })
    }
    pub fn sounds(&self) -> impl Iterator<Item = &str> {
        let parts = self.part.values().flat_map(|p| p.track.iter().map(|t| t.sound.as_str()));
        parts.chain(self.sting.values().map(|s| s.sound.as_str()))
    }
    pub fn score(&self) -> ScoreDesc {
        let part = |(i, p): (usize, &PartToml)| PartDesc {
            bars: p.bars,
            next: p.next.as_ref().and_then(|n| self.index(n).ok()).unwrap_or(i),
            layers: p
                .track
                .iter()
                .map(|t| LayerDesc { gain: gain(t.volume), fade: [t.rise[0], t.rise[1], t.fall[0], t.fall[1]] })
                .collect(),
        };
        ScoreDesc {
            bpm: self.bpm,
            beats: self.beats,
            gain: gain(self.volume),
            parts: self.part.values().enumerate().map(part).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parts_find_each_other() {
        let t = "bpm=90\nstart='a'\n[part.a]\nbars=4\nnext='b'\n[[part.a.track]]\nsound='x'\n\
                 [part.b]\nbars=2\n[[part.b.track]]\nsound='y'\nrise=[0.3,0.6]";
        let m: Music = toml::from_str(t).unwrap();
        m.check().unwrap();
        let s = m.score();
        assert_eq!((s.parts[0].next, s.parts[1].next), (1, 1));
        assert_eq!(s.parts[1].layers[0].fade, [0.3, 0.6, 2.0, 2.0]);
        let m: Music = toml::from_str(&t.replace("next='b'", "next='c'")).unwrap();
        assert!(format!("{:#}", m.check().unwrap_err()).contains("Available: a, b"));
    }
}

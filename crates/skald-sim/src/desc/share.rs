//! `[share]`: was Mitspieler einer Simulation sehen, die der Server rechnet, und worum sie bitten dürfen.
use crate::share::ASKS;
use anyhow::{Result, ensure};
use serde::Deserialize;

/// Wer rechnet
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShareWay {
    /// Nur der Server. Gäste hören, was sich ändert
    #[default]
    Changes,
    /// Jeder alles. Über die Leitung gehen nur Befehle
    Together,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ShareDesc {
    /// `false`: Jedes Programm rechnet seine eigene
    pub on: bool,
    pub way: ShareWay,
    /// Höchstens so viele kB je Sekunde und Gast
    pub budget: f32,
    /// Meter. Doppelt so weit weg kommt etwas seltener
    pub near: f32,
    /// Bitten, die der Server annimmt
    pub ask: Vec<String>,
}
impl Default for ShareDesc {
    fn default() -> Self {
        Self { on: true, way: ShareWay::Changes, budget: 48.0, near: 150.0, ask: ASKS.map(String::from).to_vec() }
    }
}
impl ShareDesc {
    pub(super) fn check(&self) -> Result<()> {
        ensure!(self.budget >= 1.0, "[share]: budget is in kB per second and must be at least 1");
        ensure!(self.near > 0.0, "[share]: near must be more than 0 metres");
        for a in &self.ask {
            ensure!(ASKS.contains(&&a[..]), "[share]: nobody can ask for '{a}'. Known: {}", ASKS.join(", "));
        }
        Ok(())
    }
}

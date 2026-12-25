use crate::share::ASKS;
use anyhow::{Result, ensure};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShareWay {
    #[default]
    Changes,
    Together,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ShareDesc {
    pub on: bool,
    pub way: ShareWay,
    pub budget: f32,
    pub near: f32,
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

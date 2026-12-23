//! Qualität beim Start: `--quality upscaler=fsr,scale=0.5`.
use super::Session;
use anyhow::{Context, Result};
use serde_json::Value;

impl Session {
    /// Einen Wert setzen, geschrieben als `schlüssel=wert`
    pub fn want(&mut self, text: &str) -> Result<()> {
        let (k, v) = text.split_once('=').with_context(|| format!("'{text}': expected <key>=<value>"))?;
        let mut j = serde_json::to_value(self.e.r.quality)?;
        let all = j.as_object_mut().context("quality is no table")?;
        let names = all.keys().cloned().collect::<Vec<_>>().join(", ");
        let old = all.get_mut(k).with_context(|| format!("Quality '{k}' does not exist. Available: {names}"))?;
        // Was keine Zahl und kein true/false ist, ist ein Name
        *old = serde_json::from_str(v).unwrap_or_else(|_| Value::from(v));
        self.e.r.quality = serde_json::from_value(j).with_context(|| format!("quality.{k} = {v}"))?;
        self.auto_scale &= k != "scale";
        Ok(())
    }
}

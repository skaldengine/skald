//! `[[accept]]`: ein Befund von `skald inspect`, der so gewollt ist.
use super::SceneDesc;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AcceptDesc {
    /// Art des Befunds, zum Beispiel `floats`
    pub kind: String,
    /// Name oder Modell, `*` am Ende steht für beliebigen Rest. Leer: das Bild als Ganzes
    #[serde(default)]
    pub thing: String,
    /// Warum es so sein soll. Pflicht, sonst weiß es später niemand mehr
    pub reason: String,
}
impl SceneDesc {
    pub(super) fn check_accept(&self, name: &str) -> Result<()> {
        for a in &self.accept {
            ensure!(
                !a.reason.trim().is_empty(),
                "scenes/{name}.toml: [[accept]] kind = \"{}\" needs a reason, for example \"hangs on a rope\"",
                a.kind
            );
        }
        Ok(())
    }
}

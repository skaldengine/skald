use super::SceneDesc;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AcceptDesc {
    pub kind: String,
    #[serde(default)]
    pub thing: String,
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

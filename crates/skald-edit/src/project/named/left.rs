use super::super::Project;
use crate::json;
use anyhow::Result;

const GAME: &str = "game.toml";

impl Project {
    pub fn left_out(&self) -> Vec<String> {
        let all = self.table(GAME, "build").and_then(|t| self.get(t, "leave_out"));
        all.and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default()
    }
    pub fn bring(&mut self, scene: &str, along: bool) -> Result<()> {
        let mut all = self.left_out();
        let at = all.iter().position(|s| s == scene);
        match (at, self.table(GAME, "build")) {
            (Some(at), Some(t)) if along => self.unset(t, &format!("leave_out.{at}")),
            (None, Some(t)) if !along => {
                all.push(scene.into());
                self.set(t, "leave_out", json!(all))
            }
            (None, None) if !along => self.add_table(GAME, "build", false, json!({ "leave_out": [scene] })).map(drop),
            _ => Ok(()),
        }
    }
}

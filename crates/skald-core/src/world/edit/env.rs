use super::super::World;
use crate::{assets::Assets, scene::SceneDesc};
use anyhow::{Context, Result};
use serde_json::Value;

impl World {
    pub fn renew_env(&mut self, a: &Assets) -> Result<bool> {
        let file = format!("scenes/{}.toml", self.scene_name);
        let text = a.text(&file)?;
        if self.asked.env || self.is_flat() || !only_env(&self.scene.text, &text) {
            return Ok(false);
        }
        let was = SceneDesc::head_in(&file, &self.scene.text)?.env;
        let new = SceneDesc::head_in(&file, &text)?.env;
        if new.sky_image != was.sky_image || new.contact.is_some() != was.contact.is_some() {
            return Ok(false);
        }
        let (now, was) = (serde_json::to_value(&self.scene.env)?, serde_json::to_value(&was)?);
        let own = |k: &String, v: &Value| was.get(k) != Some(v) && !self.moods.is_pinned(k);
        if now.as_object().into_iter().flatten().any(|(k, v)| own(k, v)) {
            return Ok(false);
        }
        self.moods.check_env(&new).with_context(|| file)?;
        self.moods.unpin();
        (self.scene.env, self.scene.text) = (new, text.into());
        self.watch_env();
        Ok(true)
    }
}
fn only_env(old: &str, new: &str) -> bool {
    if [old, new].iter().any(|t| t.contains("\"\"\"") || t.contains("'''")) {
        return false;
    }
    let (a, b): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    let first = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if first == a.len() && first == b.len() {
        return true;
    }
    let left = a.len().min(b.len()) - first;
    let last = a.iter().rev().zip(b.iter().rev()).take(left).take_while(|(x, y)| x == y).count();
    let begun = a[..first].iter().rev().find(|l| is_head(l)).is_some_and(|l| is_env(l));
    let mut changed = a[first..a.len() - last].iter().chain(&b[first..b.len() - last]);
    let things = a[a.len() - last..].iter().any(|l| l.trim_start().starts_with("[["));
    begun && changed.all(|l| !is_head(l) || is_env(l)) && (a.len() == b.len() || !things)
}
fn is_head(line: &str) -> bool {
    line.trim_start().starts_with('[')
}
fn is_env(line: &str) -> bool {
    let name = line.trim_start().strip_prefix('[').and_then(|l| l.trim_start().strip_prefix("env"));
    name.is_some_and(|rest| rest.trim_start().starts_with([']', '.']))
}

#[cfg(test)]
mod tests {
    use super::*;
    const OLD: &str = "land = \"l\"\n[env]\nfog = 0.1\n[env.glare]\nstrength = 1\n[camera]\nfov = 50\n";

    #[test]
    fn only_lines_of_the_environment_count_as_such() {
        let with = |from: &str, to: &str| only_env(OLD, &OLD.replace(from, to));
        assert!(with("", "") && with("0.1", "0.2") && with("strength = 1", "strength = 2"));
        assert!(with("fog = 0.1\n", "") && with("fog = 0.1\n", "fog = 0.1\nwind = 2\n"));
        assert!(only_env(OLD, &OLD.replace("0.1", "0.2").replace("strength = 1", "strength = 3")));
        assert!(!with("50", "60") && !with("\"l\"", "\"m\"") && !with("[env.glare]", "[sky]"));
        assert!(!only_env(OLD, &OLD.replace("0.1", "0.2").replace("50", "60")));
        assert!(!with("fog = 0.1", "fog = 0.1\n[sky]\ntime = 3"));
        assert!(!with("strength = 1", "strength = \"\"\"1"));
    }
    #[test]
    fn things_below_must_keep_their_line() {
        let old = format!("{OLD}[[object]]\nname = \"a\"\n");
        assert!(only_env(&old, &old.replace("0.1", "0.2")));
        assert!(!only_env(&old, &old.replace("fog = 0.1\n", "fog = 0.1\nwind = 2\n")));
    }
}

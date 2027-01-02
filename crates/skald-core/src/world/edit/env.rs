use super::super::{Asked, World};
use crate::{assets::Assets, scene::SceneDesc};
use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::BTreeSet;

impl World {
    pub fn renew_env(&mut self, a: &Assets) -> Result<bool> {
        let file = format!("scenes/{}.toml", self.scene_name);
        let text = a.text(&file)?;
        if self.is_flat() || !only_env(&self.scene.text, &text) {
            return Ok(false);
        }
        let was = SceneDesc::head_in(&file, &self.scene.text)?.env;
        let new = SceneDesc::head_in(&file, &text)?.env;
        if new.sky_image != was.sky_image || new.contact.is_some() != was.contact.is_some() {
            self.asked.why = Some("the picture of the sky or the contact shadows are new".into());
            return Ok(false);
        }
        let [was, now, mut next] = [&was, &self.scene.env, &new].map(|e| serde_json::to_value(e).unwrap_or_default());
        let (saved, moved) = (differing(&was, &next), differing(&was, &now));
        let (asked, pinned) = (&self.asked, |p: &String| self.moods.is_pinned(head(p)));
        let bound = saved.iter().find(|p| asked.read.contains(head(p)) || asked.has_written(p));
        let other = || asked.wrote.iter().find(|p| pinned(p));
        let loose = || moved.iter().find(|p| !pinned(p) && !asked.has_written(p));
        if let Some(p) = bound.or_else(other).or_else(loose) {
            self.asked.why = Some(format!("a script reads or changes env.{}", p.replace('/', ".")));
            return Ok(false);
        }
        for p in moved.iter().filter(|p| !pinned(p)).map(|p| format!("/{p}")) {
            let (Some(to), Some(v)) = (next.pointer_mut(&p), now.pointer(&p)) else { return Ok(false) };
            *to = v.clone();
        }
        let own = serde_json::from_value(next).with_context(|| file.clone())?;
        for e in [&new, &own] {
            self.moods.check_env(e).with_context(|| file.clone())?;
        }
        self.moods.unpin();
        (self.scene.env, self.scene.text) = (new, text.into());
        self.watch_part("env");
        self.scene.env = own;
        Ok(true)
    }
}
impl Asked {
    pub fn reads(&mut self, key: &str) {
        if !self.read.contains(key) {
            self.read.insert(key.into());
        }
    }
    pub fn writes(&mut self, path: &str, v: &Value) {
        match v.as_object().filter(|o| !o.is_empty()) {
            Some(o) => o.iter().for_each(|(k, v)| self.writes(&format!("{path}/{k}"), v)),
            None if self.wrote.contains(path) => {}
            None => drop(self.wrote.insert(path.into())),
        }
    }
    fn has_written(&self, path: &str) -> bool {
        let below = |a: &str, b: &str| a.strip_prefix(b).is_some_and(|r| r.is_empty() || r.starts_with('/'));
        self.wrote.iter().any(|w| below(w, path) || below(path, w))
    }
}
fn head(path: &str) -> &str {
    path.split('/').next().unwrap_or(path)
}
fn differing(a: &Value, b: &Value) -> BTreeSet<String> {
    let (Some(x), Some(y)) = (a.as_object(), b.as_object()) else { return BTreeSet::new() };
    let mut out = BTreeSet::new();
    for k in x.keys().chain(y.keys()) {
        match (&a[k], &b[k]) {
            (a, b) if a == b => {}
            (a, b) if a.is_object() && b.is_object() => {
                out.extend(differing(a, b).into_iter().map(|p| format!("{k}/{p}")));
            }
            _ => drop(out.insert(k.clone())),
        }
    }
    out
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

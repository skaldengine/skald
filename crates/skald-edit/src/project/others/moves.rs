use super::super::Project;
use crate::{ThingId, Value, text::words};
use anyhow::{Context, Result, bail, ensure};
use serde_json::json;
use skald_core::scene::object::closest;

struct State {
    name: String,
    thing: ThingId,
    ways: Vec<Value>,
}

impl Project {
    pub fn rename_state(&mut self, file: &str, old: &str, new: &str) -> Result<()> {
        let fits = |c: char| c.is_alphanumeric() || c == '_';
        ensure!(!new.is_empty() && new.chars().all(fits), "the name of a state has only letters, digits and _");
        self.open(file)?;
        let states = self.states(file);
        let state = states.iter().find(|s| s.name == old).with_context(|| format!("{file} has no state '{old}'"))?;
        ensure!(!states.iter().any(|s| s.name == new), "{file} already has a state '{new}'");
        let root = self.root(file).context("the file is gone")?;
        let own = self.get(root, "to").and_then(|v| v.as_array().cloned()).unwrap_or_default();
        let hits = |all: &[Value]| -> Vec<usize> { (0..all.len()).filter(|i| all[*i]["state"] == old).collect() };
        let mut ways: Vec<(ThingId, String)> = hits(&own).iter().map(|i| (root, format!("to.{i}.state"))).collect();
        for s in &states {
            let name = if s.name.chars().all(fits) { s.name.clone() } else { format!("\"{}\"", s.name) };
            ways.extend(hits(&s.ways).iter().map(|i| (s.thing, format!("{name}.to.{i}.state"))));
        }
        let thing = state.thing;
        self.edit(&format!("Rename state {old}"), |p| {
            for (id, way) in &ways {
                p.set(*id, way, json!(new))?;
            }
            if p.get(root, "start").is_some_and(|s| s == old) {
                p.set(root, "start", json!(new))?;
            }
            let text = p.source(thing).context("the state is gone")?;
            let text = text.split('\n').map(|l| headed(l, old, new)).collect::<Vec<_>>().join("\n");
            p.set_source(thing, &text)
        })?;
        let now = self.states(file);
        let renamed = now.iter().any(|s| s.name == new) && !now.iter().any(|s| s.name == old);
        ensure!(renamed, "{file} does not write this state as [state.{old}], so rename it there by hand");
        Ok(())
    }
    pub(crate) fn file_of_state(&mut self, name: &str, given: Option<&str>) -> Result<String> {
        if let Some(given) = given {
            let stem = given.strip_prefix("moves/").unwrap_or(given);
            let file = format!("moves/{}.toml", stem.strip_suffix(".toml").unwrap_or(stem));
            ensure!(self.has(&file), "there is no {file}");
            return Ok(file);
        }
        let (mut found, mut known) = (vec![], vec![]);
        for file in self.below("moves") {
            self.open(&file)?;
            let all = self.states(&file).into_iter().map(|s| s.name);
            let all: Vec<String> = all.collect();
            if all.iter().any(|n| n == name) {
                found.push(file);
            }
            known.extend(all);
        }
        if found.len() > 1 {
            bail!("several files have a state '{name}': {}. Say which one with --file", found.join(", "));
        }
        let near = closest(name, known.iter().map(String::as_str)).map(|n| format!(", did you mean '{n}'?"));
        found.pop().with_context(|| format!("no file in moves/ has a state '{name}'{}", near.unwrap_or_default()))
    }
    pub(crate) fn scripts_that_say(&self, name: &str) -> Vec<String> {
        let mut out = vec![];
        for file in self.every_text().into_iter().filter(|f| f.ends_with(".luau") && !f.starts_with("packages/")) {
            let Some(text) = self.now(&file).filter(|t| t.contains(name)) else { continue };
            let all = words(&file, &text, name).unwrap_or_default();
            let line = |at: usize| text[..at].matches('\n').count() + 1;
            out.extend(all.iter().filter(|w| !w.key && w.text == name).map(|w| format!("{file}:{}", line(w.at.start))));
        }
        out.dedup();
        out
    }
    fn states(&self, file: &str) -> Vec<State> {
        let mut out = vec![];
        for i in self.list(file).iter().filter(|i| i.key == "state") {
            for (name, v) in self.values(i.id).and_then(Value::as_object).into_iter().flatten() {
                let ways = v["to"].as_array().cloned().unwrap_or_default();
                out.push(State { name: name.clone(), thing: i.id, ways });
            }
        }
        out
    }
}
fn headed(line: &str, old: &str, new: &str) -> String {
    let opens = if line.trim_start().starts_with("[[") { "[[state." } else { "[state." };
    let rest = line.trim_start().strip_prefix(opens).and_then(|r| r.strip_prefix(old));
    match rest.filter(|r| r.starts_with([']', '.'])) {
        Some(rest) => format!("{opens}{new}{rest}"),
        None => line.to_string(),
    }
}

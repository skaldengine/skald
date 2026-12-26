use super::{Played, texts};
use crate::{json, project::Project, text::is_toml};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};

#[derive(Serialize, Deserialize)]
struct Side {
    files: BTreeMap<String, Pair>,
}
#[derive(Serialize, Deserialize)]
struct Pair {
    before: Option<String>,
    after: Option<String>,
}

impl Project {
    pub fn write_trial(&self, to: &Path) -> Result<()> {
        let Some(t) = &self.trial else { return Ok(()) };
        let (start, now) = (texts(&t.files), texts(&self.files));
        let mut files = BTreeMap::new();
        for name in super::compare::touched([&start, &start, &now]) {
            let text = |f: Option<&super::Blocks>| f.map(|b| crate::project::file::text(b));
            files.insert(name.to_string(), Pair { before: text(start.get(name)), after: text(now.get(name)) });
        }
        if files.is_empty() {
            std::fs::remove_file(to).ok();
            return Ok(());
        }
        crate::project::write(to, &json!(Side { files }).to_string())
    }
    pub fn read_trial(&mut self, from: &Path) -> Result<(Played, Vec<String>)> {
        let text = std::fs::read_to_string(from).with_context(|| format!("{} is missing", from.display()))?;
        let side: Side = serde_json::from_str(&text).with_context(|| format!("{} is broken", from.display()))?;
        self.begin_trial();
        let mut missed = vec![];
        for (name, pair) in side.files.into_iter().filter(|(n, _)| is_toml(n)) {
            if let Err(e) = self.bring_pair(&name, &pair) {
                missed.push(format!("{name}: {e:#}"));
            }
        }
        let played = self.end_trial().context("nothing was played")?;
        Ok((played, missed))
    }
    fn bring_pair(&mut self, name: &str, pair: &Pair) -> Result<()> {
        if self.has(name) {
            self.open(name)?;
        }
        let now = self.files.get(name).filter(|f| !f.is_gone()).map(|f| f.text());
        anyhow::ensure!(now == pair.before, "it was changed since then");
        match &pair.after {
            Some(text) if now.is_none() => {
                self.create(name)?;
                self.set_text(name, text)
            }
            Some(text) => self.set_text(name, text),
            None => self.remove_file(name),
        }
    }
}

use super::{
    Stage,
    outline::{join, word_of},
};
use crate::{
    Value, json,
    project::{Project, fresh},
    text::{Block, write_value},
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::Map;
use skald_core::scene::object::closest;
use std::sync::Arc;

#[derive(Clone, Default, Debug)]
pub(crate) struct New<'a> {
    pub parent: Option<&'a str>,
    pub name: Option<&'a str>,
    pub prefab: Option<&'a str>,
    pub with: Map<String, Value>,
    pub before: Option<&'a str>,
    pub after: Option<&'a str>,
    pub word: Option<&'a str>,
}

impl Project {
    pub(crate) fn add_object(&mut self, stage: &Stage, new: &New) -> Result<String> {
        if let Some(text) = self.needs_upgrade(stage) {
            bail!(text);
        }
        if let Some(prefab) = new.prefab {
            self.open_prefab(prefab)?;
        }
        let outline = self.outline(stage);
        let beside = outline.beside(self, new.before, new.after)?;
        let mut above = match (new.parent, beside) {
            (Some(parent), _) => Some(outline.one(self, parent)?),
            (None, Some(beside)) => outline.all[beside.sibling()].parent,
            _ => outline.top(),
        };
        let mut name = new.name.map(|n| n.trim().trim_start_matches('/')).filter(|n| !n.is_empty());
        if let Some((front, last)) = name.and_then(|n| n.rsplit_once('/')) {
            let front = join(outline.path_of(above)?, front);
            above = Some(outline.at(&front).with_context(|| format!("there is no object '{front}', add it first"))?);
            name = Some(last);
        }
        let sibling = beside.map(|b| &outline.all[b.sibling()]);
        let fits = sibling.is_none_or(|s| s.parent == above);
        ensure!(fits, "'{}' does not stand below the same parent", sibling.map_or("", |s| s.shown()));
        let front = outline.path_of(above)?;
        let path = match name {
            Some(name) => Some(join(front, name)),
            None if front.is_empty() && new.word.is_none() => None,
            None => Some(join(front, &outline.free(front, &self.word_for(new), &[]))),
        };
        if let Some(path) = &path {
            ensure!(outline.at(path).is_none(), "there is already an object '{path}'");
        }
        let (file, at) = self.slot(&outline, above, beside)?;
        self.call(&format!(
            "Add {}",
            path.as_deref().and_then(|p| p.rsplit('/').next()).unwrap_or(&self.word_for(new))
        ));
        let mut text = String::from("[[object]]\n");
        for (key, value) in [("name", path.as_deref()), ("prefab", new.prefab)] {
            if let Some(value) = value {
                text += &format!("{key} = {}\n", write_value(&json!(value)));
            }
        }
        let block = Block::new(fresh(&mut self.next), "object", true, &text);
        let id = block.id;
        self.put_at(&file, at, vec![Arc::new(block)])?;
        self.open_prefabs()?;
        let entry = self.outline(stage).of(id).cloned().context("the new object cannot be found")?;
        for (key, value) in &new.with {
            self.set_key(stage, &entry, key, value.clone(), true)?;
        }
        let outline = self.outline(stage);
        Ok(outline.of(id).map(|e| e.path.clone()).unwrap_or_default())
    }
    pub(super) fn open_prefab(&mut self, name: &str) -> Result<()> {
        let file = format!("prefabs/{name}.toml");
        if !self.has(&file) {
            let all: Vec<String> = self.below("prefabs").iter().filter_map(|f| prefab_name(f)).collect();
            let near = closest(name, all.iter().map(String::as_str)).map(|n| format!(", did you mean '{n}'?"));
            bail!("there is no prefab '{name}'{}", near.unwrap_or_default());
        }
        self.open(&file)?;
        self.open_prefabs()
    }
    fn word_for(&self, new: &New) -> String {
        if let Some(word) = new.word {
            return word.into();
        }
        let mut values = new.with.clone();
        if let Some(prefab) = new.prefab {
            values.insert("prefab".into(), json!(prefab));
        }
        let word = word_of(&Value::Object(values)).to_string();
        let component = || {
            let first = new.with.keys().map(|k| k.split('.').next().unwrap_or(k));
            let mut known = first.filter(|k| self.components.find(k).is_ok());
            known.next().map(|k| k.rsplit(':').next().unwrap_or(k).to_string())
        };
        if word == "object" { component().unwrap_or(word) } else { word }
    }
}
fn prefab_name(file: &str) -> Option<String> {
    Some(file.strip_prefix("prefabs/")?.strip_suffix(".toml")?.into())
}

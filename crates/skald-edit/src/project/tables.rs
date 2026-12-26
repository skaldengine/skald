use super::{Project, objects::Stage};
use crate::{
    ThingId, ThingKind, Value, json,
    text::{Block, Path, is_toml, key},
};
use anyhow::{Context, Result, bail, ensure};
use skald_core::{assets::GameInfo, scene::object::closest};

const NAMES: [&str; 4] = ["name", "id", "key", "title"];
const USUAL: [&str; 15] = [
    "breakables.toml",
    "calm.toml",
    "facts.toml",
    "feats.toml",
    "hints.toml",
    "impacts.toml",
    "input.toml",
    "items.toml",
    "materials.toml",
    "net.toml",
    "pictures.toml",
    "playtest.toml",
    "settings.toml",
    "sound.toml",
    "ui.toml",
];

enum Where {
    List(Vec<ThingId>),
    At(ThingId, Vec<String>),
    Nowhere,
}

fn way(parts: &[String]) -> String {
    parts.iter().map(|p| key(p)).collect::<Vec<_>>().join(".")
}
fn row(all: &[Value], word: &str) -> Option<usize> {
    let named = |v: &Value| NAMES.iter().any(|n| v.get(n).and_then(Value::as_str) == Some(word));
    word.parse().ok().filter(|n| *n < all.len()).or_else(|| all.iter().position(named))
}
fn below(v: &Value, parts: &[String]) -> Vec<String> {
    let mut now = Some(v);
    let mut one = |part: &String| {
        let part = match now {
            Some(Value::Array(all)) => row(all, part).map_or_else(|| part.clone(), |n| n.to_string()),
            _ => part.clone(),
        };
        now = match now {
            Some(Value::Array(all)) => part.parse::<usize>().ok().and_then(|n| all.get(n)),
            other => other.and_then(|v| v.get(&part)),
        };
        part
    };
    parts.iter().map(&mut one).collect()
}
fn keys(v: &Value) -> String {
    match v {
        Value::Object(all) => all.keys().map(|k| key(k)).collect::<Vec<_>>().join(", "),
        Value::Array(all) => format!("0 to {}", all.len().saturating_sub(1)),
        _ => String::new(),
    }
}

impl Project {
    pub(crate) fn open_data(&mut self, file: &str, may_begin: bool) -> Result<()> {
        if let Some(stage) = Stage::of(file) {
            self.stage(Some(&stage.main()), "")?;
        }
        if may_begin && USUAL.contains(&file) {
            return self.open_or_create(file);
        }
        if !self.has(file) {
            let folder = file.rsplit_once('/').map_or("", |f| f.0);
            let all = if folder.is_empty() { USUAL.map(String::from).to_vec() } else { self.below(folder) };
            let near = closest(file, all.iter().map(String::as_str)).filter(|n| self.has(n));
            let near =
                near.map(|n| format!(", did you mean {n}?")).unwrap_or(". List them with: skald file list".into());
            bail!("there is no file {file}{near}");
        }
        self.open(file)
    }
    fn named_blocks(&self, file: &str, name: &str) -> Vec<&Block> {
        let all = self.files.get(file).map(|f| f.blocks.as_slice()).unwrap_or_default();
        all.iter().map(|b| &**b).filter(|b| b.key == name && b.is_thing()).collect()
    }
    fn is_list_of(&self, file: &str, name: &str) -> bool {
        self.named_blocks(file, name).iter().any(|b| b.list)
    }
    fn whereabouts(&self, file: &str, parts: &[String]) -> Result<Where> {
        let all = self.named_blocks(file, &parts[0]);
        let Some(first) = all.first() else {
            let root = self.root(file).with_context(|| format!("{file} is not open"))?;
            let v = self.values(root).cloned().unwrap_or_default();
            let is_there = v.get(&parts[0]).is_some() || parts.len() == 1;
            return Ok(if is_there { Where::At(root, below(&v, parts)) } else { Where::Nowhere });
        };
        if !first.list {
            let rest = |b: &&Block| b.values().pointer(&pointer(&below(b.values(), &parts[1..]))).is_some();
            let b = all.iter().copied().find(rest).unwrap_or(first);
            return Ok(Where::At(b.id, below(b.values(), &parts[1..])));
        }
        let Some(word) = parts.get(1) else { return Ok(Where::List(all.iter().map(|b| b.id).collect())) };
        let rows: Vec<Value> = all.iter().map(|b| b.values().clone()).collect();
        let nr = row(&rows, word).with_context(|| {
            format!("{file} has no [[{}]] '{word}'. Say its name, or its number from 0 to {}", parts[0], rows.len() - 1)
        })?;
        Ok(Where::At(all[nr].id, below(&rows[nr], &parts[2..])))
    }
    pub(crate) fn data(&mut self, file: &str, path: &str) -> Result<Value> {
        self.open_data(file, false)?;
        let text = self.text(file).unwrap_or_default();
        if !is_toml(file) {
            ensure!(path.is_empty(), "{file} is a text without keys. Read the whole file: skald data get {file}");
            return Ok(text.into());
        }
        if path.is_empty() {
            return Ok(toml::from_str(&text)?);
        }
        let parts = Path::parse(path)?.parts().to_vec();
        let (v, rest) = match self.whereabouts(file, &parts)? {
            Where::List(all) => return Ok(all.iter().filter_map(|i| self.values(*i)).cloned().collect()),
            Where::At(id, rest) => (self.values(id).cloned().unwrap_or_default(), rest),
            Where::Nowhere => (toml::from_str(&text)?, parts),
        };
        let found = v.pointer(&pointer(&rest)).cloned();
        found.with_context(|| {
            let known = (0..rest.len()).rev().find_map(|n| v.pointer(&pointer(&rest[..n])));
            format!("{file} has no '{path}'. Here is: {}", known.map(keys).unwrap_or_default())
        })
    }
    pub(crate) fn set_data(&mut self, file: &str, path: &str, v: Value) -> Result<()> {
        self.open_data(file, true)?;
        let parts = self.may_change(file, path)?;
        match self.whereabouts(file, &parts)? {
            Where::List(_) => bail!("{path} is a list of tables. Say which one: {path}.0, or its name"),
            Where::At(id, rest) if rest.is_empty() => {
                let all = v.as_object().with_context(|| format!("{path} is a table. Set its keys one by one"))?;
                all.iter().try_for_each(|(k, v)| self.set(id, &key(k), v.clone()))?;
            }
            Where::At(id, rest) => self.set(id, &way(&rest), v)?,
            Where::Nowhere => {
                let v = parts[1..].iter().rev().fold(v, |v, part| json!({ part: v }));
                self.add_table(file, &parts[0], false, v)?;
            }
        }
        self.is_sound(file)
    }
    pub(crate) fn unset_data(&mut self, file: &str, path: &str) -> Result<()> {
        self.data(file, path)?;
        let parts = self.may_change(file, path)?;
        match self.whereabouts(file, &parts)? {
            Where::List(all) => bail!("there are {} of [[{path}]]. Say which one: {path}.0, or its name", all.len()),
            Where::At(id, rest) if rest.is_empty() => self.delete(&[id.into()])?,
            Where::At(id, rest) => self.unset(id, &way(&rest))?,
            Where::Nowhere => bail!("{file} has no '{path}'"),
        }
        self.is_sound(file)
    }
    pub(crate) fn add_data(&mut self, file: &str, path: &str, list: bool, v: Value) -> Result<()> {
        self.open_data(file, true)?;
        let parts = self.may_change(file, path)?;
        if parts.len() == 1 {
            let kind = ThingKind::from_key(&parts[0]).filter(|_| Stage::of(file).is_some());
            match kind {
                Some(kind) => self.add(file, kind, v, None)?,
                None => self.add_table(file, &key(&parts[0]), list || self.is_list_of(file, &parts[0]), v)?,
            };
            return self.is_sound(file);
        }
        if let Where::At(id, rest) = self.whereabouts(file, &parts)? {
            let there = self.values(id).and_then(|all| all.pointer(&pointer(&rest)).cloned());
            let count = there.as_ref().and_then(Value::as_array).map(Vec::len);
            let is_inside = self.is_list_of(file, &parts[0]) || parts.iter().any(|p| p.parse::<usize>().is_ok());
            if count.is_some() || list {
                self.insert_table(id, &way(&rest), count.unwrap_or(0), v)?;
                return self.is_sound(file);
            }
            ensure!(there.is_none(), "{path} already exists");
            if is_inside {
                self.set(id, &way(&rest), v)?;
                return self.is_sound(file);
            }
        }
        self.put_table(file, &way(&parts), list, v)?;
        self.is_sound(file)
    }
    pub fn put_table(&mut self, file: &str, name: &str, list: bool, v: Value) -> Result<ThingId> {
        ensure!(!name.is_empty(), "a table needs a name");
        let path = Path::parse(name)?;
        let rest = way(&path.parts()[1..]);
        let Some(t) = self.table(file, path.first()).filter(|_| !rest.is_empty()) else {
            return self.add_table(file, name, list, v);
        };
        ensure!(self.get(t, &rest).is_none(), "{name} already exists");
        let old = self.source(t).unwrap_or_default();
        let gap = if old.ends_with('\n') { "" } else { "\n" };
        self.edit(&format!("Add {name}"), |p| {
            p.set_source(t, &format!("{old}{gap}[{name}]\n"))?;
            let all = v.as_object().into_iter().flatten();
            all.into_iter().try_for_each(|(k, v)| p.set(t, &format!("{rest}.{}", key(k)), v.clone()))
        })?;
        Ok(t)
    }
    pub(crate) fn write_data(&mut self, file: &str, text: &str) -> Result<()> {
        if let Some(stage) = Stage::of(file).filter(|s| self.has(&s.main())) {
            self.stage(Some(&stage.main()), "")?;
        }
        ensure!(!file.ends_with(".lock"), "{file} is written by skald itself");
        self.open_or_create(file)?;
        let ends = text.is_empty() || text.ends_with('\n');
        self.set_text(file, &if ends { text.to_string() } else { format!("{text}\n") })?;
        self.is_sound(file)
    }
    fn may_change(&self, file: &str, path: &str) -> Result<Vec<String>> {
        ensure!(is_toml(file), "{file} is a text without keys. Write the whole file: skald data write {file} TEXT");
        ensure!(
            !file.starts_with("screens/"),
            "a menu has commands of its own: skald object set NAME KEY VALUE --in MENU, skald screen"
        );
        let parts = Path::parse(path)?.parts().to_vec();
        let is_object = Stage::of(file).is_some() && ["object", "root"].contains(&parts[0].as_str());
        ensure!(!is_object, "objects have commands of their own: skald object, skald component");
        Ok(parts)
    }
    fn is_sound(&self, file: &str) -> Result<()> {
        if file != "game.toml" {
            return Ok(());
        }
        let read = toml::from_str::<GameInfo>(&self.text(file).unwrap_or_default());
        read.map(drop).map_err(|e| anyhow::anyhow!("{}. Nothing was changed", e.message().trim_end_matches('.')))
    }
}
fn pointer(parts: &[String]) -> String {
    parts.iter().map(|p| format!("/{}", p.replace('~', "~0").replace('/', "~1"))).collect()
}

use super::{
    Project,
    file::{Blocks, Disk},
    fresh,
};
use crate::{
    ThingId,
    actions::Author,
    text::{Block, Path},
};
use anyhow::{Result, bail};
use serde_json::Value;
use std::{collections::BTreeMap, sync::Arc};

pub type KeyChange = (String, Option<Value>, Option<Value>);

#[derive(Clone, Debug)]
pub struct Foreign {
    pub thing: ThingId,
    pub file: String,
    pub key: String,
    pub by: Author,
    old: Option<Arc<Block>>,
    new: Option<Arc<Block>>,
    apart: Option<Vec<KeyChange>>,
}
fn alike(a: &Block, b: &Block) -> bool {
    a.to_text().trim() == b.to_text().trim()
}
impl Foreign {
    pub fn added(&self) -> bool {
        self.old.is_none()
    }
    pub fn removed(&self) -> bool {
        self.new.is_none()
    }
    pub fn name(&self) -> Option<String> {
        let v = self.new.as_ref().or(self.old.as_ref())?.values();
        ["name", "model", "prefab", "character"].iter().find_map(|k| v.get(k)?.as_str().map(String::from))
    }
    pub fn keys(&self) -> Vec<KeyChange> {
        if let Some(keys) = &self.apart {
            return keys.clone();
        }
        let none = Value::Object(Default::default());
        let of = |b: &Option<Arc<Block>>| b.as_ref().map_or(none.clone(), |b| b.values().clone());
        let mut out = vec![];
        walk("", Some(&of(&self.old)), Some(&of(&self.new)), &mut out);
        let rows = |b: &Option<Arc<Block>>| b.as_ref().and_then(|b| b.rows()).map(|r| r.count());
        out.retain(|k| k.0 != "rows");
        let (a, b) = (rows(&self.old), rows(&self.new));
        let same = self.old.as_ref().zip(self.new.as_ref()).is_some_and(|(a, b)| alike(a, b));
        if let (Some(a), Some(b)) = (&self.old, &self.new)
            && a.is_plain()
        {
            let (a, b) = (a.to_text(), b.to_text());
            let at = a.lines().zip(b.lines()).take_while(|(a, b)| a == b).count();
            let line = |t: &str| t.lines().nth(at).map(|l| Value::from(l.trim()));
            out.push(("text".into(), line(&a), line(&b)));
        }
        if a != b || a.is_some() && !same && out.is_empty() {
            out.push(("rows".into(), a.map(Into::into), b.map(Into::into)));
        }
        out
    }
    pub fn join(&mut self, later: Foreign) {
        let same = |a: &Option<Arc<Block>>, b: &Option<Arc<Block>>| match (a, b) {
            (Some(a), Some(b)) => alike(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        if self.apart.is_some() || !same(&self.new, &later.old) {
            let mut keys = self.keys();
            for (key, was, is) in later.keys() {
                match keys.iter_mut().find(|k| k.0 == key) {
                    Some(k) => k.2 = is,
                    None => keys.push((key, was, is)),
                }
            }
            keys.retain(|k| k.1 != k.2);
            self.apart = Some(keys);
        }
        (self.new, self.file) = (later.new, later.file);
    }
    pub fn settle(&mut self, key: &str) {
        let mut keys = self.keys();
        keys.retain(|k| k.0 != key);
        self.apart = Some(keys);
    }
    pub fn stands(&self, p: &Project) -> bool {
        match (&self.old, &self.new) {
            (None, _) => p.exists(self.thing),
            (_, None) => !p.exists(self.thing),
            (_, Some(new)) => {
                let same = || p.source(self.thing).is_some_and(|now| now.trim() == new.to_text().trim());
                self.keys().iter().any(|(key, _, is)| p.get(self.thing, key) == *is) || same()
            }
        }
    }
    pub fn is_nothing(&self) -> bool {
        if let (Some(keys), Some(_), Some(_)) = (&self.apart, &self.old, &self.new) {
            return keys.is_empty();
        }
        match (&self.old, &self.new) {
            (Some(a), Some(b)) => alike(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}
fn walk(path: &str, a: Option<&Value>, b: Option<&Value>, out: &mut Vec<KeyChange>) {
    if a == b {
        return;
    }
    let table = |v: Option<&Value>| v.is_none_or(|v| v.is_object());
    if !table(a) || !table(b) {
        return out.push((path.into(), a.cloned(), b.cloned()));
    }
    let mut keys: Vec<&String> =
        [a, b].into_iter().flatten().filter_map(|v| v.as_object()).flat_map(|o| o.keys()).collect();
    keys.sort();
    keys.dedup();
    if keys.is_empty() {
        return out.push((path.into(), a.cloned(), b.cloned()));
    }
    for k in keys {
        let to = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
        walk(&to, a.and_then(|v| v.get(k)), b.and_then(|v| v.get(k)), out);
    }
}
pub(super) fn foreign<'a>(files: impl Iterator<Item = (&'a str, &'a Blocks, &'a Blocks)>, by: &Author) -> Vec<Foreign> {
    let mut all: BTreeMap<ThingId, Foreign> = BTreeMap::new();
    for (file, old, new) in files {
        for (blocks, is_new) in [(old, false), (new, true)] {
            for b in blocks.iter().filter(|b| b.is_thing()) {
                let f = all.entry(b.id).or_insert_with(|| Foreign {
                    thing: b.id,
                    file: file.into(),
                    key: b.key.clone(),
                    by: by.clone(),
                    old: None,
                    new: None,
                    apart: None,
                });
                *(if is_new { &mut f.new } else { &mut f.old }) = Some(b.clone());
            }
        }
    }
    all.into_values().filter(|f| !f.is_nothing()).collect()
}
pub(crate) fn between(file: &str, old: Option<&str>, new: Option<&str>) -> Result<Vec<Foreign>> {
    let mut p = Project::new("");
    let mut read =
        |text: Option<&str>| text.map_or(Ok(vec![]), |t| Disk::read(file, t, || fresh(&mut p.next)).map(|d| d.blocks));
    let (old, mut new) = (read(old)?, read(new)?);
    p.number(&old, &mut new);
    Ok(foreign([(file, &old, &new)].into_iter(), &Author::file()))
}

impl Project {
    pub fn take_back(&mut self, f: &Foreign, only: Option<&str>) -> Result<Vec<String>> {
        let name = f.name().unwrap_or_else(|| f.key.clone());
        let label = only.map_or_else(|| format!("Take back: {name}"), |key| format!("Take back: {name} {key}"));
        self.edit(&label, |p| match (&f.old, &f.new) {
            (None, _) if p.exists(f.thing) => p.delete(&[f.thing.into()]).map(|_| vec![]),
            (None, _) => Ok(vec![]),
            (Some(old), _) if !p.exists(f.thing) => {
                if !old.list && p.table(&f.file, &old.key).is_some() {
                    bail!("{} already has a new [{}]", f.file, old.key);
                }
                p.insert(&f.file, None, &old.to_text()).map(|_| vec![])
            }
            (Some(old), new) => {
                let now = p.source(f.thing).unwrap_or_default();
                let untouched = new.as_ref().is_none_or(|n| n.to_text().trim() == now.trim());
                if untouched && f.apart.is_none() && only.is_none() {
                    let text = old.to_text();
                    p.change(f.thing, |b| {
                        b.renew(&text);
                        Ok(())
                    })?;
                    return Ok(vec![]);
                }
                p.keys_back(f, only)
            }
        })
    }
    fn keys_back(&mut self, f: &Foreign, only: Option<&str>) -> Result<Vec<String>> {
        let mut left = vec![];
        for (key, was, is) in f.keys().into_iter().filter(|k| only.is_none_or(|only| only == k.0)) {
            if key == "rows" || key == "text" {
                left.push(key);
                continue;
            }
            let now = self.get(f.thing, &key);
            if now == is {
                self.change(f.thing, |b| b.set(&Path::parse(&key)?, was.as_ref()))?;
            } else if now != was {
                left.push(key);
            }
        }
        Ok(left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn game(name: &str, text: &str) -> (std::path::PathBuf, Project) {
        let d = std::env::temp_dir().join(format!("skald_review_{}_{name}", std::process::id()));
        std::fs::create_dir_all(d.join("scenes")).unwrap();
        std::fs::write(d.join("scenes/a.toml"), text).unwrap();
        let mut p = Project::new(&d);
        p.open_scene("a").unwrap();
        (d, p)
    }
    const A: &str = "[[entity]]\nname = \"lamp\"\nmodel = \"lamp\"\npos = [0, 0, 0]\n\n[[entity]]\nname = \"box\"\nmodel = \"box\"\npos = [1, 0, 0]\n";

    #[test]
    fn what_an_agent_did_can_be_taken_back_one_by_one() {
        let (d, mut p) = game("one", A);
        let b = A.replace("pos = [0, 0, 0]", "pos = [0, 2, 0]\nscale = 2")
            + "\n[[entity]]\nmodel = \"tree\"\npos = [5, 0, 0]\n";
        std::fs::write(d.join("scenes/a.toml"), b).unwrap();
        p.refresh().unwrap();
        let all = p.foreign_since(0);
        assert_eq!(all.len(), 2, "{all:?}");
        let (lamp, tree) = (&all[0], &all[1]);
        assert_eq!(lamp.keys().iter().map(|k| k.0.as_str()).collect::<Vec<_>>(), ["pos", "scale"]);
        assert!(tree.added() && tree.name().as_deref() == Some("tree"));
        p.set(lamp.thing, "tint", json!([1, 0, 0])).unwrap();
        p.take_back(lamp, None).unwrap();
        assert_eq!(p.get(lamp.thing, "pos"), Some(json!([0, 0, 0])));
        assert_eq!((p.get(lamp.thing, "scale"), p.get(lamp.thing, "tint")), (None, Some(json!([1, 0, 0]))));
        p.take_back(tree, None).unwrap();
        assert!(!p.exists(tree.thing));
        std::fs::remove_dir_all(d).ok();
    }
    #[test]
    fn what_was_deleted_comes_back() {
        let (d, mut p) = game("gone", A);
        std::fs::write(d.join("scenes/a.toml"), A.split_once("\n\n").unwrap().0.to_string() + "\n").unwrap();
        p.refresh().unwrap();
        let all = p.foreign_since(0);
        assert!(all.len() == 1 && all[0].removed());
        p.take_back(&all[0], None).unwrap();
        assert!(p.find("a", "box").is_some());
        std::fs::remove_dir_all(d).ok();
    }
}

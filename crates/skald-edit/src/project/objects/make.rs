use super::{
    Entry, Layer, Outline, Stage,
    names::{paths, resolve, word_for},
    outline::{is_below, join, parent},
    relocate::Moved,
    rename::twice,
};
use crate::{
    ThingId, json,
    project::{Project, fresh, query::text},
    text::{Block, Path, Style, write_value},
};
use anyhow::{Context, Result, ensure};
use std::{collections::BTreeSet, sync::Arc};

pub(super) const PLACE: [&str; 5] = ["pos", "rot", "at", "ground", "active"];

impl Project {
    fn new_prefab(&mut self, name: &str) -> Result<(String, String)> {
        let name = name.trim().trim_start_matches("prefabs/").trim_end_matches(".toml").to_string();
        ensure!(!name.is_empty(), "the prefab needs a name");
        let file = format!("prefabs/{name}.toml");
        self.create(&file)?;
        Ok((name, file))
    }
    pub(crate) fn make_variant(&mut self, prefab: &str, name: &str) -> Result<String> {
        self.open_prefab(prefab)?;
        self.call(&format!("Make variant {name}"));
        let (_, file) = self.new_prefab(name)?;
        let text = format!("[root]\nprefab = {}\n", write_value(&json!(prefab)));
        self.insert(&file, None, &text)?;
        Ok(file)
    }
    pub(crate) fn make_from(&mut self, stage: &Stage, what: &str, name: &str) -> Result<(String, Moved)> {
        let outline = self.outline(stage);
        let entry = &outline.all[outline.one(self, what)?];
        let id = self.own_block(&outline, entry)?;
        ensure!(!twice(&outline, &entry.path), "the name '{}' is used twice, rename one first", entry.shown());
        self.call(&format!("Make prefab {name}"));
        let (name, file) = self.new_prefab(name)?;
        let head = self.block(id).context("the object does not exist any more")?.clone();
        let alone = || vec![(entry.path.clone(), self.full(entry))];
        let before = if entry.named { self.snapshot(&outline, &entry.path) } else { alone() };
        let mut root = head.turned(fresh(&mut self.next), "root", false)?;
        for key in std::iter::once("name").chain(PLACE) {
            root.write(&Path::parse(key)?, None, Style::default())?;
        }
        if root.values().as_object().is_some_and(|o| !o.is_empty()) {
            self.put(&file, None, vec![Arc::new(root)])?;
        }
        let to = Stage::Prefab(name.clone());
        if entry.named {
            let below = outline.all.iter().filter(|e| e.own().is_some() && is_below(&e.path, &entry.path));
            let tops = below.filter(|e| self.holder(&outline, parent(&e.path)).is_some_and(|h| h.path == entry.path));
            for path in tops.map(|e| e.path.clone()).collect::<Vec<_>>() {
                let inner = path[entry.path.len()..].trim_start_matches('/').to_string();
                self.adopt(&outline, &path, &to, &inner)?;
            }
        }
        let keys = head.values().as_object().into_iter().flatten().map(|(k, _)| k.as_str());
        let keys: Vec<&str> = keys.filter(|k| *k != "name" && !PLACE.contains(k)).collect();
        self.change(id, |b| {
            keys.iter().try_for_each(|k| b.write(&Path::from(&[k.to_string()][..]), None, Style::default()))?;
            b.without_notes();
            b.write(&Path::parse("prefab")?, Some(&json!(name)), Style::default())
        })?;
        self.open_prefabs()?;
        let warnings = self.settle_names(&to, &paths(&outline), &entry.path, "")?;
        self.ensure_same(stage, &before, id, &str::to_string)?;
        let path = self.outline(stage).of(id).map(|e| e.path.clone()).unwrap_or_default();
        Ok((file, Moved { paths: vec![path], warnings, ..Moved::default() }))
    }
    pub(super) fn adopt(&mut self, from: &Outline, path: &str, to: &Stage, target: &str) -> Result<()> {
        let order: Vec<ThingId> = from.all.iter().filter_map(Entry::own).collect();
        let mut ids = self.subtree(from, path);
        ids.sort_by_key(|id| order.iter().position(|o| o == id));
        let mut blocks = self.lift(&ids)?;
        blocks.sort_by_key(|b| order.iter().position(|o| *o == b.id));
        for block in &mut blocks {
            let name = text(block, "name");
            let rest = name.strip_prefix(path).unwrap_or(name).trim_start_matches('/');
            let name = join(target, rest);
            let mut new = (**block).clone();
            new.write(&Path::parse("name")?, Some(&json!(name)), Style::default())?;
            *block = Arc::new(new);
        }
        if blocks.is_empty() {
            return Ok(());
        }
        let outline = self.outline(to);
        let (file, at) = self.slot(&outline, outline.at(parent(target)), None)?;
        self.put_at(&file, at, blocks).map(drop)
    }
    pub(super) fn settle_names(
        &mut self,
        prefab: &Stage,
        old: &BTreeSet<&str>,
        above: &str,
        part: &str,
    ) -> Result<Vec<String>> {
        let inside = self.outline(prefab);
        let new = paths(&inside);
        let mut warnings = vec![];
        for entry in inside.all.iter().filter(|e| e.path == part || is_below(&e.path, part)) {
            for (way, word) in self.words_of(entry) {
                let from = join(above, &entry.path);
                let Some(was) = resolve(old, &from, &word) else { continue };
                let part = was.strip_prefix(above).filter(|_| is_below(&was, above)).map(|p| p.trim_start_matches('/'));
                if part.is_some() && resolve(&new, &entry.path, &word).as_deref() == part {
                    continue;
                }
                let name = part.map(|p| word_for(&new, &entry.path, p, "", false));
                match name.filter(|n| !n.starts_with('/')) {
                    Some(name) => {
                        let mut out = Moved::default();
                        self.point(entry, &entry.path, &way, &word, &name, &mut out)?;
                        warnings.extend(out.warnings);
                    }
                    None => warnings.push(format!(
                        "{} of '{from}' names '{word}', which is not part of the prefab. Other copies may not find it",
                        way.join(".")
                    )),
                }
            }
        }
        Ok(warnings)
    }
}

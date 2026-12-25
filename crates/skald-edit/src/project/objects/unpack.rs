use super::{
    Entry, Layer, Outline, Stage,
    apply::spoken,
    drop::without,
    keys::is_own,
    outline::{is_below, join},
    values::{Full, usual},
};
use crate::{
    ThingId, Value, json,
    project::{Project, fresh},
    schema::equal,
    text::{Block, Path, Style},
};
use anyhow::{Context, Result, ensure};
use skald_core::scene::object::Components;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

const MOST: usize = 10_000;

type Snapshot = Vec<(String, Full)>;

impl Project {
    pub(crate) fn unpack_objects(&mut self, stage: &Stage, what: &str, all: bool) -> Result<Vec<String>> {
        let outline = self.outline(stage);
        let hits = outline.find(self, what)?;
        self.call(&format!("Unpack {}", outline.told(&hits)));
        let mut open = vec![];
        for entry in hits.iter().map(|i| &outline.all[*i]) {
            ensure!(entry.prefab.is_some(), "'{}' is not made from a prefab", entry.shown());
            let own = entry.own().filter(|_| entry.path.is_empty());
            open.push(own.map_or_else(|| self.own_block(&outline, entry), Ok)?);
        }
        let heads = open.clone();
        let mut count = 0;
        while let Some(id) = open.pop() {
            let new = self.unpack_one(stage, id)?;
            count += 1;
            ensure!(count < MOST, "these prefabs hold more than {MOST} others, unpack them one by one");
            let more = |id: &ThingId| self.values(*id).is_some_and(|v| v.get("prefab").is_some());
            open.extend(new.into_iter().filter(|id| all && more(id)));
        }
        let after = self.outline(stage);
        Ok(heads.iter().filter_map(|id| after.of(*id)).map(|e| e.shown().to_string()).collect())
    }
    fn unpack_one(&mut self, stage: &Stage, id: ThingId) -> Result<Vec<ThingId>> {
        let outline = self.outline(stage);
        let at = outline.all.iter().position(|e| e.own() == Some(id)).context("the object does not exist any more")?;
        let entry = &outline.all[at];
        let name = entry.prefab.clone().unwrap_or_default();
        self.open_prefab(&name)?;
        let inside = self.outline(&Stage::Prefab(name));
        let children: Vec<&Entry> = inside.all.iter().filter(|e| e.own().is_some() && !e.path.is_empty()).collect();
        let front = if children.is_empty() { entry.path.as_str() } else { outline.path_of(Some(at))? };
        let before = self.snapshot(&outline, &entry.path);
        let table = self.values(id).cloned().unwrap_or_default();
        let root = inside.all.first().and_then(Entry::own).and_then(|id| self.values(id)).cloned().unwrap_or_default();
        let inner = |part: &str| self.holder(&inside, part).is_some_and(|h| !h.path.is_empty());
        let set = table.get("set").and_then(Value::as_object).into_iter().flatten();
        let set: Vec<(String, Value)> = set.filter(|(p, _)| inner(p)).map(|(p, v)| (p.clone(), v.clone())).collect();
        let gone: Vec<String> = without(&table).filter(|p| inner(p)).map(String::from).collect();
        for part in set.iter().map(|s| &s.0).chain(&gone) {
            self.forget(id, part)?;
        }
        self.change(id, |b| b.write(&Path::parse("prefab")?, root.get("prefab"), Style::default()))?;
        self.lay_below(entry, id, &root)?;

        let mut names: BTreeMap<String, String> = BTreeMap::new();
        let mut blocks: Vec<Arc<Block>> = vec![];
        for child in &children {
            let word = if child.named { child.path.clone() } else { free(&inside, &names, child.name()) };
            let old = child.own().and_then(|id| self.block(id)).cloned().context("the prefab changed")?;
            let mut new = old.with_id(fresh(&mut self.next));
            new.write(&Path::parse("name")?, Some(&json!(join(front, &word))), Style::default())?;
            names.insert(child.path.clone(), word);
            blocks.push(Arc::new(new));
        }
        let new: Vec<ThingId> = std::iter::once(id).chain(blocks.iter().map(|b| b.id)).collect();
        if !blocks.is_empty() {
            let (file, at) = self.need(id)?;
            self.put_at(&file, at + 1, blocks)?;
        }
        self.open_prefabs()?;
        let named = |part: &str| match names.get(part) {
            Some(new) => new.clone(),
            None => part.to_string(),
        };
        let now = self.outline(stage);
        for (part, table) in &set {
            let path = join(front, &named(part));
            let part = &now.all[now.at(&path).with_context(|| format!("'{path}' got lost"))?];
            for (way, value) in self.stated(table) {
                self.set_key(stage, part, &spoken(&way), value, true)?;
            }
        }
        for part in &gone {
            let now = self.outline(stage);
            if let Some(hit) = now.at(&join(front, &named(part))) {
                self.drop_objects(&now, &[hit])?;
            }
        }
        let named = |path: &str| {
            let part = path[entry.path.len()..].trim_start_matches('/');
            if part.is_empty() { path.to_string() } else { join(front, &named(part)) }
        };
        self.ensure_same(stage, &before, id, &named)?;
        Ok(new)
    }
    fn lay_below(&mut self, entry: &Entry, id: ThingId, root: &Value) -> Result<()> {
        let layer = |part: &str| Layer { id, part: part.into() };
        self.lay_table(entry, &layer(""), root)?;
        for (part, table) in root.get("set").and_then(Value::as_object).into_iter().flatten() {
            self.lay_table(entry, &layer(part), table)?;
        }
        let has: BTreeSet<String> = self.values(id).into_iter().flat_map(without).map(String::from).collect();
        for part in without(root).filter(|p| !has.contains(*p)) {
            self.drop_part(&layer(part))?;
        }
        Ok(())
    }
    fn lay_table(&mut self, entry: &Entry, layer: &Layer, table: &Value) -> Result<()> {
        let below = table.get("prefab").is_some() || !layer.part.is_empty();
        let own = self.stated(&self.layer(layer).cloned().unwrap_or_default());
        for (way, _) in own.iter().filter(|(way, v)| !below && !is_own(way) && way.len() == 1 && *v == json!(false)) {
            self.clear_way(layer, &self.spelled(layer, way))?;
        }
        for (way, value) in self.stated(table) {
            let stands = |(old, value): &(Vec<String>, Value)| {
                *old == way || !is_own(&way) && old[0] == way[0] && (way.len() == 1 || *value == json!(false))
            };
            if !own.iter().any(stands) {
                self.put_value(entry, layer, &way, value)?;
            }
        }
        Ok(())
    }
    pub(super) fn snapshot(&self, outline: &Outline, top: &str) -> Snapshot {
        let some = outline.all.iter().filter(|e| e.path == top || is_below(&e.path, top));
        some.map(|e| (e.path.clone(), self.full(e))).collect()
    }
    pub(super) fn ensure_same(
        &self,
        stage: &Stage,
        before: &Snapshot,
        top: ThingId,
        named: &dyn Fn(&str) -> String,
    ) -> Result<()> {
        let after = self.outline(stage);
        for (i, (path, old)) in before.iter().enumerate() {
            let now = if i == 0 { after.of(top) } else { after.at(&named(path)).map(|i| &after.all[i]) };
            let same = now.is_some_and(|e| same(&self.components, old, &self.full(e)));
            ensure!(same, "'{path}' would not stay the same, so nothing was changed. Change it in the text");
        }
        Ok(())
    }
}
fn free(inside: &Outline, names: &BTreeMap<String, String>, word: &str) -> String {
    let stem = word.split('#').next().unwrap_or(word);
    let more = (2..).map(|n| format!("{stem}_{n}"));
    let used = |name: &String| inside.at(name).is_some() || names.values().any(|n| n == name);
    std::iter::once(stem.to_string()).chain(more).find(|n| !used(n)).unwrap_or_default()
}
fn same(known: &Components, a: &Full, b: &Full) -> bool {
    let words = |f: &Full| f.components.keys().cloned().collect::<BTreeSet<_>>();
    let ways = |f: &Full| -> BTreeSet<Vec<String>> {
        let own = f.own.keys().map(|k| vec![k.clone()]);
        let inner = f.components.iter().flat_map(|(w, all)| all.keys().map(move |k| vec![w.clone(), k.clone()]));
        own.chain(inner).collect()
    };
    let read = |f: &Full, way: &[String]| {
        let value = f.get(way).or_else(|| usual(known, way))?;
        let field = way.get(1).and_then(|k| known.find(&way[0]).ok()?.field(k));
        Some(field.and_then(|field| field.read(&field.name, value.clone()).ok()).unwrap_or(value))
    };
    let one = |way: &Vec<String>| match (read(a, way), read(b, way)) {
        (Some(a), Some(b)) => equal(&a, &b),
        (a, b) => a.is_none() && b.is_none(),
    };
    words(a) == words(b) && ways(a).union(&ways(b)).all(one)
}

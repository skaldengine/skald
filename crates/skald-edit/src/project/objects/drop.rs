use super::{
    Entry, Layer, Outline, Stage,
    names::{paths, resolve},
    outline::is_below,
    relocate::Moved,
    rename::twice,
};
use crate::{
    ThingId, Value, json,
    project::Project,
    text::{Path, Style},
};
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

type Parts = BTreeMap<String, BTreeSet<String>>;

impl Project {
    pub(crate) fn delete_objects(&mut self, stage: &Stage, what: &Value) -> Result<Moved> {
        let outline = self.outline(stage);
        let hits = outline.tops(outline.find_all(self, what)?);
        self.call(&format!("Delete {}", outline.told(&hits)));
        self.drop_objects(&outline, &hits)
    }
    pub(super) fn drop_objects(&mut self, before: &Outline, hits: &[usize]) -> Result<Moved> {
        let users = self.user_outlines(&before.stage)?;
        let had = self.parts_by_prefab(&before.stage, &users);
        let mut gone: Vec<ThingId> = vec![];
        for entry in hits.iter().map(|i| &before.all[*i]) {
            ensure!(!entry.path.is_empty(), "[root] is the prefab itself, it cannot be deleted");
            if self.is_part(entry) {
                let layer = entry.layers.first().cloned().context("the object does not exist any more")?;
                self.drop_part(&layer)?;
                gone.extend(self.subtree(before, &entry.path));
            } else if entry.named && !twice(before, &entry.path) {
                gone.extend(self.subtree(before, &entry.path));
            } else {
                gone.extend(entry.own());
            }
        }
        self.lift(&gone)?;
        self.forget_parts(&had, &users)?;
        let mut out = Moved::default();
        for outline in std::iter::once(before).chain(users.iter().map(|u| &u.0)) {
            let after = self.outline(&outline.stage);
            let (old, new) = (paths(outline), paths(&after));
            out.references.extend(self.orphans(&after, &old, &new));
            if outline.stage == before.stage {
                let gone: Vec<&str> = old.difference(&new).copied().collect();
                out.scripts = self.scripts_with(&gone, &new);
            }
        }
        Ok(out)
    }
    fn orphans(&self, after: &Outline, old: &BTreeSet<&str>, new: &BTreeSet<&str>) -> Vec<Value> {
        let lost = |from: &str, word: &str| {
            let was = resolve(old, from, word);
            was.is_some() && was != resolve(new, from, word)
        };
        let mut out = vec![];
        for entry in &after.all {
            for (way, word) in self.words_of(entry).into_iter().filter(|(_, word)| lost(&entry.path, word)) {
                out.push(json!({ "object": entry.shown(), "key": way.join("."), "value": word }));
            }
        }
        for (id, way, word) in self.links_in(after).into_iter().filter(|(_, _, word)| lost("", word)) {
            let at = self.stands_at(id).map(|(file, line)| format!("{file}:{line}")).unwrap_or_default();
            out.push(json!({ "object": at, "key": way.join("."), "value": word }));
        }
        out
    }
    fn parts_by_prefab(&self, stage: &Stage, users: &[(Outline, Outline)]) -> Parts {
        let all = std::iter::once(stage).chain(users.iter().map(|u| &u.0.stage));
        let names = all.filter_map(|s| match s {
            Stage::Prefab(name) => Some(name.clone()),
            Stage::Scene(_) => None,
        });
        names.map(|name| (name.clone(), self.parts_in(&name))).collect()
    }
    fn parts_in(&self, name: &str) -> BTreeSet<String> {
        self.outline(&Stage::Prefab(name.into())).all.into_iter().map(|e| e.path).collect()
    }
    fn forget_parts(&mut self, had: &Parts, users: &[(Outline, Outline)]) -> Result<()> {
        let mut gone = Parts::new();
        for (name, old) in had {
            gone.insert(name.clone(), old.difference(&self.parts_in(name)).cloned().collect());
        }
        let blocks = users.iter().flat_map(|u| &u.0.all).filter_map(Entry::own);
        for id in blocks.collect::<Vec<_>>() {
            let name = self.values(id).and_then(|v| v.get("prefab")?.as_str()).unwrap_or_default().to_string();
            for part in gone.get(&name).into_iter().flatten() {
                self.forget(id, part)?;
            }
        }
        Ok(())
    }
    pub(super) fn drop_part(&mut self, layer: &Layer) -> Result<()> {
        let table = self.values(layer.id).cloned().unwrap_or_default();
        let set = table.get("set").and_then(Value::as_object).into_iter().flatten().map(|(k, _)| k.as_str());
        let without = without(&table);
        let below = set.chain(without).filter(|p| *p == layer.part || is_below(p, &layer.part));
        for part in below.collect::<BTreeSet<_>>() {
            self.forget(layer.id, part)?;
        }
        let nr = self.values(layer.id).map_or(0, |v| self::without(v).count());
        let (name, part) = (Path::parse("without")?, json!(layer.part));
        self.change(layer.id, |b| match nr {
            0 => b.write(&name, Some(&json!([part])), Style::default()),
            _ => b.insert(&name, nr, &part),
        })
    }
    pub(super) fn forget(&mut self, id: ThingId, part: &str) -> Result<()> {
        let way = ["set".to_string(), part.to_string()];
        if self.values(id).is_some_and(|v| v.get("set").is_some_and(|s| s.get(part).is_some())) {
            self.change(id, |b| b.write(&Path::from(&way[..]), None, Style::default()))?;
            self.sweep(id, part)?;
        }
        let all: Vec<String> = self.values(id).into_iter().flat_map(without).map(String::from).collect();
        for (i, _) in all.iter().enumerate().rev().filter(|(_, p)| *p == part) {
            let way = if all.len() == 1 { vec!["without".into()] } else { vec!["without".into(), i.to_string()] };
            self.change(id, |b| b.write(&Path::from(&way[..]), None, Style::default()))?;
        }
        Ok(())
    }
}
pub(super) fn without(table: &Value) -> impl Iterator<Item = &str> {
    table.get("without").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str)
}

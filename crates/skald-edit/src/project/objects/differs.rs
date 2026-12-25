use super::{
    Layer, Outline, Stage,
    drop::without,
    keys::is_own,
    make::PLACE,
    outline::{is_below, join, parent},
    relocate::Moved,
    values::{deep, long, own_field, usual},
};
use crate::{Value, json, project::Project, schema::equal};
use anyhow::{Result, bail, ensure};

#[derive(Clone, PartialEq, Debug)]
pub(crate) enum What {
    Value { way: Vec<String>, own: Value, below: Value },
    Out,
    Added,
}
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Differs {
    pub path: String,
    pub part: String,
    pub what: What,
}
impl Differs {
    pub fn to_value(&self) -> Value {
        let path = if self.path.is_empty() { "/" } else { &self.path };
        match &self.what {
            What::Value { way, own, below } => {
                json!({ "path": path, "key": way.join("."), "own": own, "prefab": below })
            }
            What::Out => json!({ "path": path, "left_out": true }),
            What::Added => json!({ "path": path, "added": true }),
        }
    }
}

impl Project {
    pub(super) fn stated(&self, table: &Value) -> Vec<(Vec<String>, Value)> {
        let mut out = vec![];
        for (key, value) in table.as_object().into_iter().flatten() {
            if matches!(key.as_str(), "name" | "prefab" | "set" | "without") {
                continue;
            }
            if own_field(key).is_some() {
                out.push((vec![key.clone()], value.clone()));
                continue;
            }
            let word = self.components.find(key).map_or_else(|_| key.clone(), |c| self.components.word(c));
            match long(&self.components, key, value) {
                None => out.push((vec![word], json!(false))),
                Some(all) if all.is_empty() => out.push((vec![word], json!(true))),
                Some(all) => out.extend(all.into_iter().map(|(k, v)| (vec![word.clone(), k], v))),
            }
        }
        out
    }
    pub(super) fn instance(&self, outline: &Outline, i: usize) -> Result<usize> {
        let mut next = Some(i);
        while let Some(at) = next {
            let entry = &outline.all[at];
            if entry.prefab.is_some() && entry.own().is_some() {
                return Ok(at);
            }
            next = entry.parent;
        }
        bail!("'{}' is not made from a prefab", outline.all[i].shown())
    }
    pub(super) fn differences(&self, outline: &Outline, instance: usize) -> Vec<Differs> {
        let entry = &outline.all[instance];
        let Some(id) = entry.own() else { return vec![] };
        let table = self.values(id).cloned().unwrap_or_default();
        let mut out = vec![];
        let mut tell = |part: &str, table: &Value| {
            let path = join(&entry.path, part);
            let below = outline.at(&path).map(|i| self.full_of(outline.all[i].layers.get(1..).unwrap_or_default()));
            let below = below.unwrap_or_default();
            for (way, own) in self.stated(table) {
                let old = match way.len() {
                    1 if !is_own(&way) => Some(json!(below.components.contains_key(&way[0]))),
                    _ => below.get(&way).or_else(|| usual(&self.components, &way)),
                };
                let what = What::Value { way, own, below: old.unwrap_or_default() };
                out.push(Differs { path: path.clone(), part: part.into(), what });
            }
        };
        tell("", &table);
        for (part, table) in table.get("set").and_then(Value::as_object).into_iter().flatten() {
            tell(part, table);
        }
        for part in without(&table) {
            out.push(Differs { path: join(&entry.path, part), part: part.into(), what: What::Out });
        }
        for own in outline.all.iter().filter(|e| e.own().is_some() && is_below(&e.path, &entry.path)) {
            let holder = self.holder(outline, parent(&own.path));
            if holder.is_some_and(|h| h.path == entry.path) {
                let part = own.path[entry.path.len()..].trim_start_matches('/').to_string();
                out.push(Differs { path: own.path.clone(), part, what: What::Added });
            }
        }
        out
    }
    pub(super) fn chosen(&self, outline: &Outline, i: usize, key: Option<&str>) -> Result<(usize, Vec<Differs>)> {
        let instance = self.instance(outline, i)?;
        let (top, asked) = (&outline.all[instance], &outline.all[i].path);
        let key = key.map(|key| self.way(key)).transpose()?;
        let mut all = self.differences(outline, instance);
        all.retain(|d| match (&d.what, &key) {
            _ if d.path != *asked && !is_below(&d.path, asked) => false,
            (What::Value { way, .. }, Some(key)) => way.starts_with(key) || key.starts_with(way),
            (What::Value { way, .. }, None) => d.path != top.path || !PLACE.contains(&way[0].as_str()),
            (_, key) => key.is_none(),
        });
        Ok((instance, all))
    }
    pub(crate) fn changes_of(&mut self, stage: &Stage, what: &str) -> Result<Vec<Value>> {
        let outline = self.outline(stage);
        let mut out = vec![];
        for i in outline.find(self, what)? {
            out.extend(self.chosen(&outline, i, None)?.1.iter().map(Differs::to_value));
        }
        Ok(out)
    }
    pub(crate) fn revert(&mut self, stage: &Stage, what: &str, key: Option<&str>) -> Result<Moved> {
        let outline = self.outline(stage);
        let hits = outline.tops(outline.find(self, what)?);
        let of = outline.told(&hits);
        self.call(&match key {
            Some(key) => format!("Take back {key} of {of}"),
            None => format!("Take back the changes of {of}"),
        });
        let (mut some, mut gone) = (false, vec![]);
        for i in hits {
            let (instance, all) = self.chosen(&outline, i, key)?;
            let Some(id) = outline.all[instance].own() else { continue };
            some |= !all.is_empty();
            for Differs { path, part, what } in all {
                match what {
                    What::Value { way, .. } => self.take_back_key(&outline, &path, &Layer { id, part }, &way, key)?,
                    What::Out => self.forget(id, &part)?,
                    What::Added => gone.extend(outline.at(&path)),
                }
            }
        }
        ensure!(some, "{}", same_as_prefab(&of, key));
        if gone.is_empty() { Ok(Moved::default()) } else { self.drop_objects(&outline, &gone) }
    }
    fn take_back_key(
        &mut self,
        outline: &Outline,
        path: &str,
        layer: &Layer,
        way: &[String],
        key: Option<&str>,
    ) -> Result<()> {
        let deep_key = key.is_some_and(|k| k.contains('.'));
        match outline.at(path).map(|i| &outline.all[i]) {
            Some(entry) if !is_own(way) => {
                let inner = self.full_of(entry.layers.get(1..).unwrap_or_default());
                if inner.components.contains_key(&way[0]) || deep_key {
                    self.unset_way(entry, layer, way).map(drop)
                } else {
                    self.clear_way(layer, &self.spelled(layer, &way[..1]))
                }
            }
            _ => self.clear_way(layer, way),
        }
    }
    pub(super) fn drop_if_same(&mut self, stage: &Stage, path: &str, layer: &Layer, way: &[String]) -> Result<()> {
        let outline = self.outline(stage);
        let Some(entry) = outline.at(path).map(|i| &outline.all[i]) else { return Ok(()) };
        let inner = self.full_of(entry.layers.get(1..).unwrap_or_default());
        if way.len() == 1 && !is_own(way) {
            let word = self.spelled(layer, way);
            let on = self.layer(layer).and_then(|t| deep(t, &word)).is_some_and(|v| *v != json!(false));
            let same = inner.components.contains_key(&way[0]) == on;
            return if same { self.clear_way(layer, &word) } else { Ok(()) };
        }
        let same = inner.get(way).zip(self.full(entry).get(way)).is_some_and(|(a, b)| equal(&a, &b));
        if same { self.unset_way(entry, layer, way).map(drop) } else { Ok(()) }
    }
}
pub(super) fn same_as_prefab(of: &str, key: Option<&str>) -> String {
    match key {
        Some(key) => format!("{of} does not change {key} of its prefab"),
        None => format!("{of} is the same as its prefab"),
    }
}

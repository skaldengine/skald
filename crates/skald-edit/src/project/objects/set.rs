use super::{
    Entry, Layer, Stage,
    keys::{is_own, patched, top},
    values::{deep, long, order_of, usual},
};
use crate::{
    ThingId, Value,
    project::Project,
    schema::equal,
    text::{Path, Style},
};
use anyhow::{Context, Result, ensure};
use serde_json::Map;
use skald_core::scene::object::Owner;

impl Project {
    pub(crate) fn set_objects(&mut self, stage: &Stage, what: &Value, pairs: &Map<String, Value>) -> Result<()> {
        let outline = self.outline(stage);
        let hits = outline.find_all(self, what)?;
        let keys: Vec<&str> = pairs.keys().map(String::as_str).collect();
        ensure!(!keys.is_empty(), "say what to change: a key and its value");
        let of = match &hits[..] {
            [one] => outline.all[*one].shown().to_string(),
            all => format!("{} objects", all.len()),
        };
        self.call(&format!("Set {} of {of}", keys.join(", ")));
        for (key, value) in pairs {
            let mut some = false;
            for i in &hits {
                some |= self.set_key(stage, &outline.all[*i], key, value.clone(), false)?;
            }
            let word = self.way(key)?.swap_remove(0);
            ensure!(some, "{of} has no component '{word}'. Add it with: skald component add WHAT {word}");
        }
        Ok(())
    }
    pub(crate) fn set_key(
        &mut self,
        stage: &Stage,
        entry: &Entry,
        key: &str,
        value: Value,
        adds: bool,
    ) -> Result<bool> {
        let way = self.way(key)?;
        let full = self.full(entry);
        let has = is_own(&way) || full.components.contains_key(&way[0]);
        if !has && !adds && way.len() > 1 {
            return Ok(false);
        }
        let value = self.fitting(&way, &full, value)?;
        let layer = self.outer(stage, entry)?;
        if !is_own(&way) && way.len() == 1 && value.is_boolean() {
            return self.switch(entry, &layer, &way, value == Value::Bool(true)).map(|_| true);
        }
        let inner = self.full_of(entry.layers.get(1..).unwrap_or_default());
        let below = is_own(&way) || inner.components.contains_key(&way[0]);
        let engine = is_own(&way) || self.components.find(&way[0]).is_ok_and(|c| c.from == Owner::Engine);
        let plain = || usual(&self.components, &way).filter(|_| engine);
        let before = if below { inner.get(&way).or_else(plain) } else { plain() };
        let told = long(&self.components, &way[0], &value).filter(|_| !is_own(&way) && way.len() == 1);
        let told = told.map_or_else(|| value.clone(), Value::Object);
        if before.is_some_and(|b| equal(&b, &told)) {
            self.unset_way(entry, &layer, &way)?;
            if !has {
                self.put_way(&layer, &way[..1], Value::Bool(true))?;
            }
            return Ok(true);
        }
        self.put_value(entry, &layer, &way, value)?;
        Ok(true)
    }
    fn switch(&mut self, entry: &Entry, layer: &Layer, way: &[String], on: bool) -> Result<()> {
        let inner = self.full_of(entry.layers.get(1..).unwrap_or_default());
        let below = inner.components.contains_key(&way[0]);
        let has = self.full(entry).components.contains_key(&way[0]);
        let way = &self.spelled(layer, way)[..];
        match (on, has, below) {
            (true, true, _) | (false, false, _) => Ok(()),
            (true, false, false) | (false, true, true) => self.put_way(layer, way, Value::Bool(on)),
            (true, false, true) | (false, true, false) => self.clear_way(layer, way),
        }
    }
    pub(super) fn outer(&mut self, stage: &Stage, entry: &Entry) -> Result<Layer> {
        if let Some(layer) = entry.layers.first() {
            return Ok(layer.clone());
        }
        let main = stage.main();
        let id = match self.table(&main, "root") {
            Some(id) => id,
            None => {
                let top = self.root(&main).with_context(|| format!("{main} is not open"))?;
                self.insert(&main, Some(top), "[root]\n")?
            }
        };
        Ok(Layer { id, part: String::new() })
    }
    fn spelled(&self, layer: &Layer, way: &[String]) -> Vec<String> {
        let table = self.layer(layer).and_then(Value::as_object);
        let same = |key: &&String| self.components.find(key).is_ok_and(|c| self.components.word(c) == way[0]);
        let word = table.filter(|t| !is_own(way) && !t.contains_key(&way[0])).and_then(|t| t.keys().find(same));
        let mut out = way.to_vec();
        if let Some(word) = word {
            out[0] = word.clone();
        }
        out
    }
    pub(super) fn put_value(&mut self, entry: &Entry, layer: &Layer, way: &[String], value: Value) -> Result<()> {
        let way = self.spelled(layer, way);
        let written = |way: &[String]| self.layer(layer).and_then(|t| deep(t, way)).cloned();
        let top = top(&way);
        if way.len() > top && written(&way[..top]).is_none() {
            let now = self.full(entry).get(&way[..top]).or_else(|| usual(&self.components, &way[..top]));
            if now.as_ref().is_some_and(Value::is_array) {
                let all = patched(now, &way[top..], value)?;
                return self.put_value(entry, layer, &way[..top], all);
            }
        }
        if is_own(&way) || way.len() == 1 {
            return self.put_way(layer, &way, value);
        }
        let component = self.components.find(&way[0]).ok();
        let main = component.and_then(|c| c.field(c.main.as_deref()?));
        let short = |all: &Map<String, Value>| {
            let main = main?;
            let one = all.get(&main.name).filter(|v| all.len() == 1 && main.want.takes(v))?;
            Some(one.clone())
        };
        let mut all = match written(&way[..1]) {
            Some(Value::Object(_)) => return self.put_way(layer, &way, value),
            Some(old) => long(&self.components, &way[0], &old).unwrap_or_default(),
            None => Map::new(),
        };
        let was = written(&way[..1]).is_some();
        let old = all.remove(&way[1]);
        all.insert(way[1].clone(), patched(old, &way[2..], value.clone())?);
        match short(&all) {
            Some(one) => self.put_way(layer, &way[..1], one),
            None if was => self.put_way(layer, &way[..1], Value::Object(all)),
            None => self.put_way(layer, &way, value),
        }
    }
    pub(super) fn put_way(&mut self, layer: &Layer, way: &[String], value: Value) -> Result<()> {
        if self.layer(layer).and_then(|t| deep(t, way)).is_some_and(|old| equal(old, &value)) {
            return Ok(());
        }
        let fields = if way.len() == 1 { order_of(self.components.find(&way[0]).ok()) } else { vec![] };
        self.write_at(layer, way, Some(&value), &fields)
    }
    fn write_at(&mut self, layer: &Layer, way: &[String], value: Option<&Value>, fields: &[String]) -> Result<()> {
        let front = if layer.part.is_empty() { vec![] } else { vec!["set", layer.part.as_str()] };
        let path = Path::below(&front, way);
        let style = Style { dotted: !front.is_empty(), fields };
        self.change(layer.id, |b| b.write(&path, value, style))
    }
    pub(super) fn unset_way(&mut self, entry: &Entry, layer: &Layer, way: &[String]) -> Result<bool> {
        let way = self.spelled(layer, way);
        let table = self.layer(layer).cloned().unwrap_or_default();
        let component = !is_own(&way);
        let short = table.get(&way[0]).filter(|v| component && !v.is_object());
        let whole = match short {
            Some(short) if way.len() > 1 => {
                let all = long(&self.components, &way[0], short).unwrap_or_default();
                if way.len() > 2 || !all.contains_key(&way[1]) {
                    return Ok(false);
                }
                true
            }
            _ if deep(&table, &way).is_none() => return Ok(false),
            _ => way.len() == 1,
        };
        self.clear_way(layer, if whole { &way[..1] } else { &way[..] })?;
        if component && way.len() > 1 {
            let inner = self.full_of(entry.layers.get(1..).unwrap_or_default());
            let word = self.components.find(&way[0]).map(|c| self.components.word(c));
            let below = word.is_ok_and(|w| inner.components.contains_key(&w));
            let rest = self.layer(layer).and_then(|t| t.get(&way[0])).cloned();
            let empty = rest.as_ref().is_none_or(|v| v.as_object().is_some_and(|o| o.is_empty()));
            match (empty, below) {
                (true, false) => self.put_way(layer, &way[..1], Value::Bool(true))?,
                (true, true) if rest.is_some() => self.clear_way(layer, &way[..1])?,
                _ => {}
            }
        }
        Ok(true)
    }
    pub(super) fn clear_way(&mut self, layer: &Layer, way: &[String]) -> Result<()> {
        if self.layer(layer).is_some_and(|t| deep(t, way).is_some()) {
            self.write_at(layer, way, None, &[])?;
        }
        self.sweep(layer.id, &layer.part)
    }
    pub(super) fn sweep(&mut self, id: ThingId, part: &str) -> Result<()> {
        if part.is_empty() {
            return Ok(());
        }
        for way in [vec!["set".to_string(), part.to_string()], vec!["set".to_string()]] {
            let empty = |v: &Value| v.as_object().is_some_and(|o| o.is_empty());
            if self.values(id).and_then(|v| deep(v, &way)).is_some_and(empty) {
                self.change(id, |b| b.write(&Path::from(&way[..]), None, Style::default()))?;
            }
        }
        Ok(())
    }
}

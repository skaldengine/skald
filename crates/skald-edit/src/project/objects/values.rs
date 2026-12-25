use super::{Entry, Layer};
use crate::{Value, project::Project};
use serde_json::Map;
use skald_core::scene::object::{At, Component, Components, Field, look, own};
use std::collections::BTreeMap;

#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct Full {
    pub own: Map<String, Value>,
    pub components: BTreeMap<String, Map<String, Value>>,
}
impl Full {
    fn lay(&mut self, known: &Components, table: &Value) {
        for (key, value) in table.as_object().into_iter().flatten() {
            if matches!(key.as_str(), "name" | "prefab" | "set" | "without") {
                continue;
            }
            if let Some(field) = own_field(key) {
                let value = field.read(key, value.clone()).unwrap_or_else(|_| value.clone());
                merge(self.own.entry(key.clone()).or_insert(Value::Null), value);
                continue;
            }
            let word = known.find(key).map_or_else(|_| key.clone(), |c| known.word(c));
            match long(known, key, value) {
                Some(new) => {
                    let old = self.components.entry(word).or_default();
                    new.into_iter().for_each(|(k, v)| merge(old.entry(k).or_insert(Value::Null), v));
                }
                None => drop(self.components.remove(&word)),
            }
        }
    }
    pub fn get(&self, way: &[String]) -> Option<Value> {
        let (first, rest) = way.split_first()?;
        let part = match (self.own.get(first), rest.split_first()) {
            (Some(value), _) => return deep(value, rest).cloned(),
            (None, None) => return self.components.get(first).cloned().map(Value::Object),
            (None, Some((key, more))) => (self.components.get(first)?.get(key)?, more),
        };
        deep(part.0, part.1).cloned()
    }
}
pub(super) fn deep<'v>(value: &'v Value, way: &[String]) -> Option<&'v Value> {
    way.iter().try_fold(value, |v, key| match v {
        Value::Array(list) => list.get(key.parse::<usize>().ok()?),
        _ => v.get(key),
    })
}
pub(in crate::project) fn own_field(key: &str) -> Option<&'static Field> {
    own().field(key).or_else(|| look().field(key))
}
fn merge(old: &mut Value, new: Value) {
    match (old, new) {
        (Value::Object(old), Value::Object(new)) => {
            new.into_iter().for_each(|(k, v)| merge(old.entry(k).or_insert(Value::Null), v));
        }
        (old, new) => *old = new,
    }
}
pub(super) fn nowhere() -> At {
    At::new("", 0)
}
pub(super) fn long(known: &Components, key: &str, value: &Value) -> Option<Map<String, Value>> {
    if let Some(table) = value.as_object() {
        return Some(table.clone());
    }
    let short = known.find(key).ok().map(|c| c.read_short(value.clone(), &nowhere()));
    match short {
        Some(Ok(Some(stated))) => Some(stated.into_iter().map(|(k, s)| (k, s.value)).collect()),
        Some(Ok(None)) => None,
        _ => (*value != Value::Bool(false)).then(Map::new),
    }
}
pub(super) fn usual(known: &Components, way: &[String]) -> Option<Value> {
    let (first, rest) = way.split_first()?;
    if let Some(field) = own_field(first) {
        return deep(field.default.as_ref()?, rest).cloned();
    }
    let (key, more) = rest.split_first()?;
    let component = known.find(first).ok()?;
    if key == "active" {
        return more.is_empty().then_some(Value::Bool(true));
    }
    deep(component.field(key)?.default.as_ref()?, more).cloned()
}
pub(super) fn order_of(component: Option<&Component>) -> Vec<String> {
    component.into_iter().flat_map(|c| &c.fields).map(|f| f.name.clone()).collect()
}

impl Project {
    pub(super) fn layer(&self, layer: &Layer) -> Option<&Value> {
        let values = self.values(layer.id)?;
        if layer.part.is_empty() { Some(values) } else { values.get("set")?.get(&layer.part) }
    }
    pub(super) fn full_of(&self, layers: &[Layer]) -> Full {
        let mut full = Full::default();
        for table in layers.iter().rev().filter_map(|l| self.layer(l)) {
            full.lay(&self.components, table);
        }
        full
    }
    pub(crate) fn full(&self, entry: &Entry) -> Full {
        self.full_of(&entry.layers)
    }
}

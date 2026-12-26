use super::{Component, Components, Field, Want, describe::MOVES, engine, look, own, tidy::tidy};
use crate::EntityDesc;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

type Table = Map<String, Value>;

const NAMES: [&str; 3] = ["model", "character", "car"];
const TABLES: [&str; 9] = ["light", "fire", "effect", "sprite", "ladder", "rope", "boat", "plane", "collider"];

#[derive(Default)]
struct Said {
    own: Table,
    components: BTreeMap<String, Table>,
}

pub fn written(e: &EntityDesc, known: &Components) -> Table {
    let Said { mut own, components } = said(e, known);
    for component in known.iter() {
        let word = known.word(component);
        let Some(all) = components.get(&word) else { continue };
        own.insert(word, short(component, all));
    }
    own
}
pub fn changed(now: &EntityDesc, before: &EntityDesc, known: &Components) -> Table {
    let (now, before) = (said(now, known), said(before, known));
    let usual = |key: &str| own().field(key).or(look().field(key)).and_then(|f| f.default.clone());
    let mut out = Table::new();
    apart(&now.own, &before.own, "", usual, &mut out);
    for component in known.iter() {
        let name = &known.word(component);
        match (now.components.get(name), before.components.get(name)) {
            (Some(all), None) => drop(out.insert(name.clone(), short(component, all))),
            (None, Some(_)) => drop(out.insert(name.clone(), json!(false))),
            (Some(now), Some(before)) => {
                let usual = |key: &str| match key {
                    "active" => Some(json!(true)),
                    key => component.field(key)?.default.clone(),
                };
                apart(now, before, &format!("{name}."), usual, &mut out);
            }
            _ => {}
        }
    }
    out
}
fn apart(now: &Table, before: &Table, front: &str, usual: impl Fn(&str) -> Option<Value>, out: &mut Table) {
    let new = now.iter().filter(|(key, value)| before.get(*key).is_none_or(|old| !same(old, value)));
    out.extend(new.map(|(key, value)| (format!("{front}{key}"), value.clone())));
    let gone = before.keys().filter(|key| !now.contains_key(*key));
    out.extend(gone.filter_map(|key| Some((format!("{front}{key}"), usual(key)?))));
}
fn short(component: &Component, all: &Table) -> Value {
    let main = component.main.as_ref().and_then(|main| component.field(main));
    let main = main.filter(|f| f.want != Want::YesNo && all.len() == 1).and_then(|f| all.get(&f.name));
    match main {
        Some(value) => value.clone(),
        None if all.is_empty() => json!(true),
        None => Value::Object(all.clone()),
    }
}
fn said(e: &EntityDesc, known: &Components) -> Said {
    let mut out = Said::default();
    let Ok(Value::Object(all)) = serde_json::to_value(e) else { return out };
    out.own = other(&look().fields, &all);
    if !e.visible {
        out.own.insert("visible".into(), json!(false));
    }
    if !e.tags.is_empty() {
        out.own.insert("tags".into(), json!(e.tags));
    }
    let mut tables: BTreeMap<&str, Table> = BTreeMap::new();
    for name in NAMES {
        let value = all.get(name).filter(|v| v.as_str().is_some_and(|v| !v.is_empty()));
        tables.extend(value.map(|v| (name, one("name", v.clone()))));
    }
    tables.extend(e.climb.map(|on| ("climb", one("on", json!(on)))));
    tables.extend((!e.breaks).then(|| ("breaks", one("on", json!(false)))));
    tables.extend((e.falls > 0.0).then(|| ("falls", one("mass", json!(e.falls)))));
    if let Some(solid) = all.get("collider").and_then(Value::as_object).filter(|_| e.mass > 0.0) {
        let moves = solid.iter().filter(|(k, _)| MOVES.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone()));
        tables.insert("body", moves.chain(one("mass", json!(e.mass))).collect());
    }
    for name in TABLES {
        match all.get(name) {
            Some(Value::Object(table)) => drop(tables.insert(name, table.clone())),
            Some(Value::String(word)) => drop(tables.insert(name, one("name", json!(word)))),
            _ => {}
        }
    }
    tables.extend(all.get("body").and_then(Value::as_object).map(|table| ("body2d", table.clone())));
    let sound = e.sound.as_ref().and_then(|s| serde_json::to_value(&**s).ok());
    tables.extend(sound.as_ref().and_then(Value::as_object).map(|table| ("sound", table.clone())));
    for component in engine::all() {
        if let Some(table) = tables.get(component.name.as_str()) {
            out.components.insert(component.name.clone(), other(&component.fields, table));
        }
    }
    for (word, value) in &e.components {
        let Ok(component) = known.find(word) else { continue };
        let all = component.table(value);
        let mut own = other(&component.fields, &all);
        own.extend(all.get("active").filter(|on| **on == json!(false)).map(|on| ("active".to_string(), on.clone())));
        out.components.insert(known.word(component), own);
    }
    out
}
fn one(key: &str, value: Value) -> Table {
    Table::from_iter([(key.to_string(), value)])
}
fn other(fields: &[Field], all: &Table) -> Table {
    let one = |f: &Field| {
        let value = tidy(all.get(&f.name).filter(|v| !v.is_null())?.clone());
        let usual = f.default.as_ref().is_some_and(|usual| same(usual, &value));
        (f.must || !usual).then(|| (f.name.clone(), value))
    };
    fields.iter().filter_map(one).collect()
}
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        _ => a == b,
    }
}

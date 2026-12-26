use super::{
    super::{Ent, R, Script, access::with, entity::handle, error::clean},
    engine::kept,
    known::known,
    loaded,
};
use crate::scene::object::{Component, Owner, Want};
use anyhow::Result;
use mlua::{Function, Lua, LuaSerdeExt, Table, Value};
use serde_json::{Map, Value as Json, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Told {
    pub components: Map<String, Json>,
    pub variables: BTreeSet<String>,
    pub lost: BTreeSet<String>,
}
type Named<'a> = &'a dyn Fn(u32) -> Option<String>;

impl Script {
    pub fn told(&self, ids: &[u32], named: Named) -> Result<BTreeMap<u32, Told>> {
        self.ready()?;
        let _call = self.watch.call();
        let all = ids.iter().map(|id| Ok((*id, told(&self.lua, *id, named)?)));
        all.collect::<R<_>>().map_err(clean)
    }
}
fn told(lua: &Lua, id: u32, named: Named) -> R<Told> {
    let found = known(lua)?;
    let (stated, vehicle) = with(lua, |w| {
        let stated = w.get(id).and_then(|e| e.components.as_deref().cloned()).unwrap_or_default();
        let is_wheel = |id: &u32| w.get(*id).is_some_and(|e| kept(e, "wheel").is_some());
        let cart = w.yard.carts.iter().find(|c| c.id == id && c.wheels.iter().all(is_wheel));
        let vehicle = cart.and_then(|c| serde_json::to_value(&c.desc).ok());
        (stated, vehicle)
    })?;
    let mut out = Told::default();
    for (word, value) in &stated {
        if found.all.find(word).is_ok_and(|c| c.file.is_empty()) {
            out.components.insert(word.clone(), value.clone());
        }
    }
    out.components.extend(vehicle.map(|v| ("vehicle".to_string(), v)));
    let Some(module) = loaded(lua) else { return Ok(out) };
    for one in module.get::<Function>("told")?.call::<Vec<Table>>(handle(lua, id)?)? {
        let component = found.all.find(&one.get::<String>("name")?).map_err(mlua::Error::runtime)?;
        let raw = stated.iter().find(|(word, _)| found.all.find(word).is_ok_and(|c| c == component));
        let raw = raw.map(|(_, value)| component.table(value)).unwrap_or_default();
        let (word, mut own) = (found.all.word(component), Map::new());
        for pair in one.get::<Table>("values")?.pairs::<String, Value>() {
            let (key, value) = pair?;
            let Some(field) = component.field(&key) else { continue };
            let old = raw.get(&key).or(field.default.as_ref());
            match read(lua, value, &field.want, named) {
                Some(new) => {
                    let as_before = old.filter(|old| alike(&field.want, old, &new)).cloned();
                    own.insert(key, as_before.unwrap_or(new));
                }
                None => {
                    own.extend(old.map(|old| (key.clone(), old.clone())));
                    out.lost.insert(format!("{word}.{key}"));
                }
            }
        }
        if !one.get::<bool>("active")? {
            own.insert("active".into(), json!(false));
        }
        out.components.insert(word.clone(), Json::Object(own));
        out.variables.extend(variables(component, &one)?.iter().map(|key| format!("{word}.{key}")));
    }
    Ok(out)
}
fn variables(component: &Component, one: &Table) -> R<Vec<String>> {
    if component.from == Owner::Engine { Ok(vec![]) } else { one.get("others") }
}
fn read(lua: &Lua, value: Value, want: &Want, named: Named) -> Option<Json> {
    match value {
        Value::UserData(u) => named(u.borrow::<Ent>().ok()?.0).map(|name| json!(format!("/{name}"))),
        Value::Table(all) if *want == Want::Objects => {
            let one = |value: mlua::Result<Value>| read(lua, value.ok()?, &Want::Object, named);
            all.sequence_values::<Value>().map(one).collect::<Option<Vec<_>>>().map(Json::Array)
        }
        value => {
            let value: Json = lua.from_value(value).ok()?;
            let bare = *want == Want::List && value.as_object().is_some_and(Map::is_empty);
            Some(if bare { json!([]) } else { value })
        }
    }
}
fn alike(want: &Want, old: &Json, new: &Json) -> bool {
    let list = |v: &Json| v.as_array().cloned().unwrap_or_else(|| vec![v.clone()]);
    match want {
        Want::Vector => {
            let (old, new) = (list(old), list(new));
            let at = |all: &[Json], i: usize| all.get(i).and_then(Json::as_f64).unwrap_or(0.0);
            (0..3).all(|i| at(&old, i) as f32 == at(&new, i) as f32)
        }
        Want::Object => match (old.as_str(), new.as_str()) {
            (Some(old), Some(new)) => {
                new.strip_suffix(old).is_some_and(|front| front.is_empty() || front.ends_with('/'))
            }
            _ => false,
        },
        Want::Objects => {
            let (old, new) = (list(old), list(new));
            old.len() == new.len() && old.iter().zip(&new).all(|(old, new)| alike(&Want::Object, old, new))
        }
        _ => old == new || old.is_number() && old.as_f64() == new.as_f64(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_was_written_differently_is_the_same() {
        assert!(alike(&Want::Vector, &json!([0, 1]), &json!([0.0, 1.0, 0.0])));
        assert!(!alike(&Want::Vector, &json!([0, 1]), &json!([0.0, 1.0, 2.0])));
        assert!(alike(&Want::Object, &json!("lever"), &json!("/hall/lever")));
        assert!(!alike(&Want::Object, &json!("lever"), &json!("/hall/clever")));
        assert!(alike(&Want::Objects, &json!("a"), &json!(["/a"])));
        assert!(!alike(&Want::Objects, &json!(["a"]), &json!(["/a", "/b"])));
        assert!(alike(&Want::Number, &json!(5), &json!(5.0)));
    }
}

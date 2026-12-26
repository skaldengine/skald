use super::{
    super::{
        Ent, R,
        access::{V3, attempt, with},
        entity::handle,
        error::{bad, err},
        physics::VehicleU,
    },
    engine::{Values, has, kept, read, switch, take, write},
    known::known,
};
use crate::{
    scene::object::{At, Component, Want},
    world::World,
};
use glam::Vec3;
use mlua::{Lua, LuaSerdeExt, MetaMethod, Table, UserData, UserDataMethods, Value, serde::SerializeOptions};
use serde_json::Value as Json;

struct Part {
    id: u32,
    kind: Component,
}

fn at() -> At {
    At::new("", 0)
}
fn value(lua: &Lua, kind: &Component, key: &str, all: &Values) -> R<Value> {
    let field = kind.field(key);
    let v = all.get(key).filter(|v| !v.is_null()).or(field.and_then(|f| f.default.as_ref()));
    let Some(v) = v else { return Ok(Value::Nil) };
    if field.is_some_and(|f| f.want == Want::Vector)
        && let Ok(v) = serde_json::from_value::<Vec3>(v.clone())
    {
        return mlua::IntoLua::into_lua(V3(v), lua);
    }
    lua.to_value_with(v, SerializeOptions::new().set_array_metatable(false).serialize_unit_to_null(false))
}
fn checked(kind: &Component, key: &str, v: Json) -> R<Json> {
    kind.read(key, v, &at()).map(|s| s.value).map_err(|f| mlua::Error::runtime(f.text))
}
fn gone<T>(w: &World, id: u32, name: &str) -> R<T> {
    match w.get(id).is_some() {
        true => bad(format!("{} has no component '{name}' any more", w.said(id))),
        false => bad(format!("{name}: this object no longer exists")),
    }
}
fn told(w: &World, id: u32, e: anyhow::Error) -> mlua::Error {
    err(e.context(w.said(id)))
}

impl UserData for Part {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method(MetaMethod::Index, |lua, t, key: String| {
            let name = &t.kind.name;
            match &key[..] {
                "object" => return handle(lua, t.id),
                "active" => {
                    let on = with(lua, |w| {
                        let off = w.get(t.id).and_then(|e| kept(e, name)?.get("active")?.as_bool());
                        off.unwrap_or_else(|| has(w, t.id, name))
                    })?;
                    return Ok(Value::Boolean(on));
                }
                _ => {}
            }
            if t.kind.field(&key).is_none() {
                checked(&t.kind, &key, Json::Null)?;
            }
            let all = attempt(lua, |w| read(w, t.id, name).map_or_else(|| gone(w, t.id, name), Ok))?;
            value(lua, &t.kind, &key, &all)
        });
        m.add_meta_method(MetaMethod::NewIndex, |lua, t, (key, v): (String, Value)| {
            let name = &t.kind.name;
            if key == "object" {
                return bad(format!("{name}.object is only to read. Move the object with e.parent"));
            }
            let v = checked(&t.kind, &key, lua.from_value(v)?)?;
            attempt(lua, |w| {
                if !has(w, t.id, name) {
                    return gone(w, t.id, name);
                }
                let done = match v.as_bool().filter(|_| key == "active") {
                    Some(on) => switch(w, t.id, name, on),
                    None => write(w, t.id, name, Values::from_iter([(key, v)])),
                };
                done.map_err(|e| told(w, t.id, e))
            })
        });
        m.add_meta_method(MetaMethod::ToString, |lua, t, ()| {
            with(lua, |w| format!("{} on {}", t.kind.name, w.said(t.id)))
        });
        m.add_meta_method(MetaMethod::Eq, |_, t, other: Value| {
            let other = other.as_userdata().and_then(|u| u.borrow::<Part>().ok());
            Ok(other.is_some_and(|o| (o.id, &o.kind.name) == (t.id, &t.kind.name)))
        });
    }
}

fn of(lua: &Lua, name: &str) -> R<Component> {
    known(lua)?.all.find(name).cloned().map_err(mlua::Error::runtime)
}
fn stated(lua: &Lua, kind: &Component, raw: Value) -> R<Values> {
    let main = kind.main.as_deref();
    let list = raw.as_table().is_some_and(|t| t.raw_len() > 0);
    let values: Json = match (raw, main) {
        (Value::Boolean(true) | Value::Nil, _) => Json::Object(Values::new()),
        (raw @ Value::Table(_), _) if !list || main.is_none() => lua.from_value(raw)?,
        (raw, Some(main)) => Json::Object(Values::from_iter([(main.to_string(), lua.from_value(raw)?)])),
        (raw, None) => {
            return bad(format!("{} has to be a table with its values, not a {}", kind.name, raw.type_name()));
        }
    };
    let mut out = Values::new();
    let given = match values {
        Json::Object(given) => given,
        Json::Array(list) if list.is_empty() => Values::new(),
        _ => return bad(format!("{} has to be a table with names: {0} = {{ … }}", kind.name)),
    };
    for (key, v) in given {
        let v = checked(kind, &key, v)?;
        out.insert(key, v);
    }
    Ok(out)
}
pub(in crate::script) fn give(lua: &Lua, id: u32, name: &str, raw: Value) -> R<()> {
    let kind = of(lua, name)?;
    let mut values = stated(lua, &kind, raw)?;
    let on = values.remove("active").is_none_or(|on| on != Json::Bool(false));
    attempt(lua, |w| {
        let missing = kind.fields.iter().find(|f| f.must && !values.contains_key(&f.name));
        if let Some(f) = missing.filter(|_| !has(w, id, &kind.name)) {
            return bad(format!("{}: {} needs '{}'", w.said(id), kind.name, f.name));
        }
        write(w, id, &kind.name, values).map_err(|e| told(w, id, e))?;
        switch(w, id, &kind.name, on).map_err(|e| told(w, id, e))
    })
}
pub(in crate::script) fn lose(lua: &Lua, id: u32, name: &str) -> R<bool> {
    attempt(lua, |w| take(w, id, name).map_err(|e| told(w, id, e)))
}
pub(super) fn register(lua: &Lua, t: &Table) -> R<()> {
    let engine = |lua: &Lua, (e, name): (Ent, String)| {
        if !with(lua, |w| has(w, e.0, &name))? {
            return Ok(Value::Nil);
        }
        let made = match &name[..] {
            "vehicle" => lua.create_userdata(VehicleU(e.0))?,
            _ => lua.create_userdata(Part { id: e.0, kind: of(lua, &name)? })?,
        };
        Ok(Value::UserData(made))
    };
    t.set("engine", lua.create_function(engine)?)?;
    t.set("give", lua.create_function(|lua, (e, name, raw): (Ent, String, Value)| give(lua, e.0, &name, raw))?)?;
    t.set("take", lua.create_function(|lua, (e, name): (Ent, String)| lose(lua, e.0, &name))?)
}

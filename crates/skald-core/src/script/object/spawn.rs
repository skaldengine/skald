use super::place::{euler, socket};
use crate::{
    scene::{
        EntityDesc, PrefabDesc, Scale,
        object::{Place, closest},
        quat_deg,
    },
    script::{
        Ent, R,
        access::{attempt, with},
        component,
        entity::handle,
        error::{bad, err},
        parts,
    },
    world::{AttachTo, World},
};
use mlua::{Lua, LuaSerdeExt, Table, Value};
use std::{collections::HashSet, sync::LazyLock};

static KEYS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let plain = serde_json::to_value(EntityDesc::default()).unwrap_or_default();
    plain.as_object().into_iter().flat_map(|all| all.keys().cloned()).collect()
});
const PREFAB: [&str; 6] = ["prefab", "name", "pos", "rot", "scale", "ground"];

#[derive(Default)]
struct Order {
    keys: Option<Table>,
    parent: Option<u32>,
    at: Option<String>,
    parts: Option<Table>,
    own: Option<Table>,
    engine: Vec<(String, Value)>,
    off: bool,
}
fn later(name: &str, v: &Value, flat: bool) -> bool {
    match name {
        "body" => !flat,
        "light" | "collider" => !v.is_table(),
        "model" => v.is_table(),
        _ => false,
    }
}
fn sort(lua: &Lua, t: Table) -> R<Order> {
    let (prefab, flat) = (t.contains_key("prefab")?, with(lua, |w| w.is_flat())?);
    let (rest, own) = (lua.create_table()?, lua.create_table()?);
    let mut o = Order::default();
    for pair in t.pairs::<Value, Value>() {
        let (key, v) = pair?;
        let Some(name) = key.as_string().map(|s| s.to_string_lossy()) else {
            return bad("world:spawn: write names in front of the values: { model = \"crate\", pos = v3(0, 1, 0) }");
        };
        match &name[..] {
            "parent" => match v.as_userdata().map(|u| u.borrow::<Ent>()) {
                Some(Ok(e)) => o.parent = Some(e.0),
                _ => return bad(format!("world:spawn: parent has to be an object, not a {}", v.type_name())),
            },
            "at" => o.at = Some(lua.unpack(v)?),
            "active" => o.off = v == Value::Boolean(false),
            "parts" => o.parts = v.as_table().cloned(),
            "mist" if !matches!(component::is_own(lua, &name)?, Ok(true)) => {
                if prefab {
                    return bad("world:spawn: 'mist' cannot be set for a whole prefab. \
                         Set it on the object afterwards: e:mist{ density = 0.1 }");
                }
                rest.set(key, v)?;
            }
            "body2d" if flat => rest.set("body", v)?,
            _ if later(&name, &v, flat) => o.engine.push((name, v)),
            _ if if prefab { PREFAB.contains(&&*name) } else { KEYS.contains(&name) } => rest.set(key, v)?,
            _ => match component::is_own(lua, &name)? {
                Ok(true) => own.set(key, v)?,
                Ok(false) => o.engine.push((name, v)),
                Err(problem) => return bad(format!("world:spawn: {}", told(&name, prefab, problem))),
            },
        }
    }
    o.engine.sort_by_key(|(name, _)| rank(name));
    if !own.is_empty() {
        o.own = Some(own);
    }
    o.keys = Some(rest);
    Ok(o)
}
fn rank(name: &str) -> usize {
    ["model", "collider", "body", "wheel", "vehicle"].iter().position(|n| *n == name).unwrap_or(9)
}
fn told(name: &str, prefab: bool, problem: String) -> String {
    match name {
        _ if name.contains(':') || !problem.starts_with("there is no component") => return problem,
        _ if prefab && KEYS.contains(name) => {
            return format!("'{name}' cannot be set for a whole prefab. Set it on the object afterwards: e.{name} = …");
        }
        _ => {}
    }
    let keys = KEYS.iter().map(String::as_str).chain(["parent", "active", "at", "prefab"]);
    match closest(name, keys) {
        Some(near) => format!("there is no key and no component '{name}', did you mean '{near}'?"),
        None => problem.replace("there is no component", "there is no key and no component"),
    }
}

fn below(w: &World, o: &Order, local: Place) -> R<(Place, AttachTo)> {
    let Some(up) = o.parent else { return Ok((local, AttachTo::Root)) };
    if w.get(up).is_none() {
        return bad("world:spawn: the parent no longer exists");
    }
    let to = match &o.at {
        Some(name) => socket(w, up, name).map_err(err)?,
        None => AttachTo::Root,
    };
    Ok((w.carrier(up, to).below(local), to))
}
fn hang(w: &mut World, id: u32, o: &Order, local: Place, to: AttachTo, ground: bool) -> anyhow::Result<()> {
    if let Some(up) = o.parent {
        if ground {
            w.hang_in_place(id, Some(up))?;
        } else {
            w.hang_below(id, Some(up), local, to)?;
        }
        w.renew_names(id);
    }
    if o.off { w.activate(id, false) } else { Ok(()) }
}

pub(in crate::script) fn spawn(lua: &Lua, t: Table) -> R<Value> {
    let mut o = sort(lua, t)?;
    let rest = o.keys.take().map_or_else(|| lua.create_table(), Ok)?;
    if o.at.is_some() && o.parent.is_none() {
        return bad("world:spawn: at names a bone of the parent, so parent is needed as well");
    }
    if let Some(own) = &o.own {
        let who = rest.get::<Option<String>>("name")?.or(rest.get::<Option<String>>("model").unwrap_or_default());
        component::call::<()>(
            lua,
            "check",
            (who.unwrap_or_else(|| "world:spawn".into()), own, rest.contains_key("prefab")?),
        )?;
    }
    let id = if rest.contains_key("prefab")? { prefab(lua, rest, &o)? } else { one(lua, rest, &o)? };
    for (name, v) in std::mem::take(&mut o.engine) {
        let done = match v {
            Value::Boolean(false) => component::lose(lua, id, &name).map(drop),
            v => component::give(lua, id, &name, v),
        };
        if let Err(e) = done {
            component::remove(lua, id)?;
            return Err(e);
        }
    }
    parts::wire(lua, o.parts.map(|p| (id, p)), o.own.map(|own| (id, own)))?;
    handle(lua, id)
}
fn one(lua: &Lua, rest: Table, o: &Order) -> R<u32> {
    let mut d: EntityDesc = lua.from_value(Value::Table(rest))?;
    d.parts = parts::plain(lua, o.parts.as_ref())?;
    d.components = parts::plain(lua, o.own.as_ref())?;
    let local = Place { pos: d.pos, rot: quat_deg(d.rot), scale: d.scale.vec() };
    attempt(lua, |w| {
        let (place, to) = below(w, o, local)?;
        if o.parent.is_some() {
            (d.pos, d.rot, d.scale) = (place.pos, euler(place.rot), Scale::Each(place.scale.to_array()));
        }
        let id = w.spawn(&d).map_err(err)?;
        hang(w, id, o, local, to, d.ground).map_err(|e| back(w, id, e))?;
        Ok(id)
    })
}
fn prefab(lua: &Lua, rest: Table, o: &Order) -> R<u32> {
    let mut d: PrefabDesc = lua.from_value(Value::Table(rest))?;
    let local = Place { pos: d.pos, rot: quat_deg(d.rot), scale: glam::Vec3::splat(d.scale) };
    attempt(lua, |w| {
        let (place, to) = below(w, o, local)?;
        if o.parent.is_some() {
            (d.pos, d.rot, d.scale) = (place.pos, euler(place.rot), place.scale.x);
        }
        let id = w.spawn_prefab(&d).map_err(err)?;
        hang(w, id, o, local, to, d.ground).map_err(|e| back(w, id, e))?;
        if o.own.is_some() {
            w.unwired.push(id);
        }
        Ok(id)
    })
}
fn back(w: &mut World, id: u32, e: anyhow::Error) -> mlua::Error {
    w.remove(id);
    err(e.context("world:spawn"))
}

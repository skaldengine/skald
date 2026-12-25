mod engine;
mod fault;
mod hints;
mod known;
mod part;

use super::{
    R, Script,
    access::with,
    entity::{handle, handles},
    error::clean,
    require::Read,
};
use crate::world::World;
use anyhow::Result;
use fault::Faults;
use known::Known;
use mlua::{FromLuaMulti, Function, IntoLuaMulti, Lua, MultiValue, Table, Value};
use skald_packages::Packages;

pub(super) use fault::plain;
pub(super) use known::{BUILT, is_own};
pub(super) use part::give;

const MODULE: &str = "skald/component";

#[derive(Default)]
struct Living {
    module: Option<Table>,
    seen: (usize, u32),
}

pub(super) fn register(lua: &Lua, packs: &Packages, read: &Read) -> R<()> {
    lua.set_app_data(Living::default());
    lua.set_app_data(Faults::default());
    lua.set_app_data(Known::new(packs, read));
    let t = lua.create_table()?;
    known::register(lua, &t)?;
    fault::register(lua, &t)?;
    part::register(lua, &t)?;
    let near = |lua: &Lua, (e, word): (Option<super::Ent>, String)| {
        let found = with(lua, |w| w.find_near(e.map(|e| e.0), &word))?;
        match found {
            Ok(id) => Ok((handle(lua, id)?, None)),
            Err(problem) => Ok((Value::Nil, Some(problem))),
        }
    };
    t.set("near", lua.create_function(near)?)?;
    t.set("said", lua.create_function(|lua, e: super::Ent| with(lua, |w| w.said(e.0)))?)?;
    t.set("awake", lua.create_function(|lua, e: super::Ent| with(lua, |w| w.tree.is_active(e.0)))?)?;
    let order = |lua: &Lua, all: Vec<super::Ent>| {
        let ids: Vec<u32> = all.iter().map(|e| e.0).collect();
        let ids = with(lua, |w| w.in_order(&ids))?;
        handles(lua, ids)
    };
    t.set("order", lua.create_function(order)?)?;
    lua.globals().set("_objects", t)
}
fn loaded(lua: &Lua) -> Option<Table> {
    lua.app_data_ref::<Living>().and_then(|l| l.module.clone())
}
fn module(lua: &Lua) -> R<Table> {
    if let Some(m) = loaded(lua) {
        return Ok(m);
    }
    let m: Table = lua.globals().get::<Function>("require")?.call(MODULE)?;
    if let Some(mut l) = lua.app_data_mut::<Living>() {
        l.module = Some(m.clone());
    }
    Ok(m)
}
pub(super) fn camera(w: &World, id: u32) -> Option<serde_json::Map<String, serde_json::Value>> {
    engine::kept(w.get(id)?, "camera")
}
pub(super) fn call<T: FromLuaMulti>(lua: &Lua, what: &str, with: impl IntoLuaMulti) -> R<T> {
    module(lua)?.get::<Function>(what)?.call(with)
}
fn tell(lua: &Lua, what: &str, with: impl IntoLuaMulti) -> R<()> {
    loaded(lua).map_or(Ok(()), |m| m.get::<Function>(what)?.call(with))
}
pub(super) fn send(lua: &Lua, to: Vec<u32>, what: String, more: MultiValue) -> R<usize> {
    let Some(m) = loaded(lua) else { return Ok(0) };
    let mut all: Vec<Value> =
        vec![Value::Table(lua.create_sequence_from(handles(lua, to)?)?), Value::String(lua.create_string(what)?)];
    all.extend(more);
    m.get::<Function>("send")?.call(MultiValue::from_iter(all))
}

pub(super) fn wire(lua: &Lua, new: Vec<u32>, own: Option<(u32, Table)>) -> R<()> {
    let list = lua.create_table()?;
    let ids = with(lua, |w| {
        w.settle();
        w.in_order(&new)
    })?;
    for id in ids {
        let stated = with(lua, |w| w.get(id).and_then(|e| e.components.clone()))?;
        let all: Table = match stated {
            Some(all) => known::plain(lua, &all)?,
            None => lua.create_table()?,
        };
        if let Some((_, own)) = own.as_ref().filter(|o| o.0 == id) {
            for pair in own.pairs::<Value, Value>() {
                let (name, value) = pair?;
                all.set(name, value)?;
            }
        }
        list.push(lua.create_sequence_from([handle(lua, id)?, Value::Table(all)])?)?;
    }
    if list.raw_len() == 0 { Ok(()) } else { call(lua, "wire", list) }
}
pub(super) fn switch(w: &mut World, id: u32, on: bool) -> Result<()> {
    w.activate(id, on)
}
pub(super) fn switched(lua: &Lua, id: u32) -> R<()> {
    if loaded(lua).is_none() {
        return Ok(());
    }
    let all = with(lua, |w| w.tree.stretch(id))?;
    tell(lua, "switched", handles(lua, all)?)
}
pub(super) fn remove(lua: &Lua, id: u32) -> R<()> {
    let all = with(lua, |w| w.tree.stretch(id))?;
    if loaded(lua).is_some() {
        tell(lua, "leaving", handles(lua, all)?)?;
    }
    with(lua, |w| w.remove(id))
}
pub(super) fn sweep(lua: &Lua) -> R<()> {
    if loaded(lua).is_none() {
        return Ok(());
    }
    let now = with(lua, |w| w.census())?;
    let old = lua.app_data_mut::<Living>().map(|mut l| std::mem::replace(&mut l.seen, now));
    if old == Some(now) { Ok(()) } else { tell(lua, "sweep", ()) }
}

impl Script {
    pub fn close(&self) -> Result<()> {
        let _call = self.watch.call();
        tell(&self.lua, "leave", ()).map_err(clean)
    }
    pub fn faults(&self) -> Vec<String> {
        self.lua.app_data_ref::<Faults>().map(|f| f.list.clone()).unwrap_or_default()
    }
    pub fn is_faulty(&self) -> bool {
        self.lua.app_data_ref::<Faults>().is_some_and(|f| !f.list.is_empty())
    }
    pub fn renew(&self) -> Result<()> {
        let _call = self.watch.call();
        super::code::forget();
        if let Some(known) = self.lua.app_data_ref::<Known>() {
            known.forget();
        }
        if let Some(mut faults) = self.lua.app_data_mut::<Faults>() {
            *faults = Faults::default();
        }
        tell(&self.lua, "renew", ()).map_err(clean)
    }
    pub fn component_files(&self) -> Vec<std::path::PathBuf> {
        self.lua.app_data_ref::<Known>().map(|k| k.used()).unwrap_or_default()
    }
}

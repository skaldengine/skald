use super::{
    R, Script,
    access::with,
    code,
    error::{bad, clean},
};
use anyhow::Result;
use mlua::{Function, Lua, LuaSerdeExt, Table, Value, serde::SerializeOptions};
use std::ffi::c_void;

const DEEPEST: usize = 100;
const LIVE: &str = include_str!("../../lua/store.luau");

pub(super) fn register(lua: &Lua) -> R<()> {
    let t = lua.create_table()?;
    t.set("get", lua.create_function(get)?)?;
    t.set("put", lua.create_function(put)?)?;
    lua.globals().set("_store", t)
}
pub(super) fn wake(lua: &Lua) -> R<()> {
    code::run(lua, "skald/store.luau", LIVE)
}
fn get(lua: &Lua, k: String) -> R<Value> {
    let plain =
        SerializeOptions::new().set_array_metatable(false).serialize_none_to_null(false).serialize_unit_to_null(false);
    with(lua, |w| w.store.get(&k).map_or(Ok(Value::Nil), |v| lua.to_value_with(v, plain)))?
}
pub(super) fn saveable(v: &Value, what: &str) -> R<()> {
    walk(v, what, &mut Vec::new())
}
fn walk(v: &Value, what: &str, above: &mut Vec<*const c_void>) -> R<()> {
    let Value::Table(t) = v else { return Ok(()) };
    if above.contains(&t.to_pointer()) {
        return bad(format!("{what} contains itself, a saved game cannot hold that"));
    }
    if above.len() == DEEPEST {
        return bad(format!(
            "{what} is nested more than {DEEPEST} tables deep, a saved game cannot hold that. \
             Keep a list and let its entries name each other by number"
        ));
    }
    above.push(t.to_pointer());
    for pair in t.pairs::<Value, Value>() {
        walk(&pair?.1, what, above)?;
    }
    above.pop();
    Ok(())
}
fn put(lua: &Lua, (k, v, checked): (String, Value, Option<bool>)) -> R<()> {
    if checked != Some(true) {
        saveable(&v, &format!("store.{k}"))?;
    }
    let v: serde_json::Value = lua.from_value(v)?;
    with(lua, |w| {
        if v.is_null() {
            w.store.remove(&k);
        } else {
            w.store.insert(k, v);
        }
        w.store_dirty = true;
    })
}
fn call(lua: &Lua, what: &str) -> R<()> {
    lua.globals().get::<Table>("_store")?.get::<Function>(what)?.call(())
}
pub(super) fn settle(lua: &Lua) -> R<()> {
    call(lua, "settle")
}
pub(super) fn turn(lua: &Lua) -> R<()> {
    call(lua, "turn")
}
impl Script {
    pub fn settle(&self) -> Result<()> {
        if self.asleep {
            return Ok(());
        }
        let _call = self.watch.call();
        settle(&self.lua).map_err(clean)
    }
}

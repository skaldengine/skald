//! `store`: der Spielstand, eine Tabelle, die Szenenwechsel und Neustarts übersteht.
use super::{R, access::with};
use mlua::{Lua, LuaSerdeExt, UserData, UserDataMethods, Value, serde::SerializeOptions};

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("store", StoreU)
}
struct StoreU;
impl UserData for StoreU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method("__index", |lua, _, k: String| {
            // Listen ohne Kennzeichen, damit table.clone mit ihnen geht
            let plain = SerializeOptions::new().set_array_metatable(false);
            with(lua, |w| w.store.get(&k).map_or(Ok(Value::Nil), |v| lua.to_value_with(v, plain)))?
        });
        m.add_meta_method("__newindex", |lua, _, (k, v): (String, Value)| {
            let v: serde_json::Value = lua.from_value(v)?;
            with(lua, |w| {
                if v.is_null() {
                    w.store.remove(&k);
                } else {
                    w.store.insert(k, v);
                }
                w.store_dirty = true;
            })
        });
    }
}

use super::{R, access::with, entity::handle, error::err, files::all_std};
use crate::files;
use mlua::{Function, Lua, LuaSerdeExt, Table, Value, serde::DeserializeOptions};
use serde_json::Map;
use skald_packages::Packages;
use std::{collections::BTreeMap, path::PathBuf};

pub(super) fn register(lua: &Lua, packs: &Packages) -> R<()> {
    let engine = all_std().filter_map(|(n, _)| Some((n.strip_prefix("skald/parts/")?.to_string(), n.to_string())));
    let mut all: BTreeMap<String, String> = engine.collect();
    let names = |all: Vec<PathBuf>| {
        let own = all.into_iter().filter(|f| f.extension().is_some_and(|x| x == "luau"));
        own.filter_map(|f| Some(f.file_stem()?.to_str()?.to_string())).collect::<Vec<_>>()
    };
    let own = names(files::list(packs.game.join("scripts/parts")));
    for p in packs.list.iter() {
        let by = &p.info.name;
        for n in names(p.list("parts")) {
            if !own.contains(&n) && all.get(&n).is_some_and(|m| m.starts_with("skald/")) {
                packs.may_replace("parts", &n, by).map_err(err)?;
            }
            all.insert(n.clone(), format!("{by}/parts/{n}"));
        }
    }
    all.extend(own.into_iter().map(|n| (n.clone(), format!("parts/{n}"))));
    lua.globals().set("_parts", lua.create_function(move |lua, ()| lua.to_value(&all))?)
}
pub(super) fn plain(lua: &Lua, parts: Option<&Table>) -> R<Map<String, serde_json::Value>> {
    let Some(t) = parts else { return Ok(Map::new()) };
    let all = DeserializeOptions::new().deny_unsupported_types(false);
    let mut v: serde_json::Value = lua.from_value_with(Value::Table(t.clone()), all)?;
    let empty = |v: &serde_json::Value| v.as_array().is_some_and(|a| a.is_empty());
    let Some(m) = v.as_object_mut() else { return Ok(Map::new()) };
    for p in m.values_mut() {
        if let Some(p) = p.as_object_mut() {
            p.retain(|_, v| !v.is_null());
        } else if empty(p) {
            *p = serde_json::json!({});
        }
    }
    Ok(std::mem::take(m))
}
type Own = Option<(u32, Table)>;
pub(super) fn wire(lua: &Lua, own: Own, components: Own) -> R<()> {
    let new = with(lua, |w| std::mem::take(&mut w.unwired))?;
    if new.is_empty() {
        return Ok(());
    }
    let of = |parts: bool| {
        let has = move |e: &crate::world::Entity| if parts { e.parts.is_some() } else { e.components.is_some() };
        with(lua, |w| new.iter().copied().filter(|id| w.get(*id).is_some_and(has)).collect::<Vec<u32>>())
    };
    let (old, mut now) = (of(true)?, of(false)?);
    let mut done = Ok(());
    if !old.is_empty() {
        let require: Function = lua.globals().get("require")?;
        let give: Function = require.call::<Table>("skald/parts")?.get("_give")?;
        for id in old {
            let raw = own.as_ref().filter(|o| o.0 == id).map(|o| o.1.clone());
            done = done.and(handle(lua, id).and_then(|h| give.call::<()>((h, raw))));
        }
    }
    now.extend(components.iter().map(|o| o.0).filter(|id| !now.contains(id)).collect::<Vec<_>>());
    if now.is_empty() { done } else { done.and(super::component::wire(lua, now, components)) }
}

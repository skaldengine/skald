use super::notes::Notes;
use crate::{
    scene::object::{Component, Field, Owner, Want, closest},
    script::{R, code::chunk, watch::Watch},
};
use mlua::{Function, Lua, LuaSerdeExt, Table, Value};
use serde::Deserialize;
use std::collections::BTreeMap;

const WORDS: &str = include_str!("../../../lua/component/words.luau");

#[derive(Default, Deserialize)]
#[serde(default)]
struct Told {
    main: Option<String>,
    help: BTreeMap<String, String>,
    fields: Vec<Field>,
}

pub fn declared(name: &str, from: Owner, file: &str, text: &str) -> Result<Component, String> {
    let told = ask(file, text).map_err(|e| {
        let all = e.to_string();
        let first = all.lines().next().unwrap_or_default();
        let plain = first.trim_start_matches("runtime error: ").trim_start_matches("syntax error: ");
        if plain.starts_with(file) { plain.to_string() } else { format!("{file}: {plain}") }
    })?;
    let mut made = Component { name: name.into(), from, file: file.into(), main: told.main, ..Default::default() };
    let notes = Notes::new(text);
    made.fields = told.fields;
    made.fields.sort_by_cached_key(|f| (notes.place(&f.name), f.name.clone()));
    for f in &mut made.fields {
        f.help = told.help.get(&f.name).cloned().unwrap_or_else(|| notes.of(&f.name));
        let is_empty = f.default.as_ref().and_then(|d| d.as_object()).is_some_and(|d| d.is_empty());
        if is_empty && matches!(f.want, Want::List | Want::Objects) {
            f.default = Some(serde_json::json!([]));
        }
    }
    made.help = told.help.get("").cloned().unwrap_or_else(|| notes.above());
    let named = told.help.keys().filter(|k| !k.is_empty()).chain(&made.main);
    for key in named {
        if made.field(key).is_none() {
            let near = closest(key, made.fields.iter().map(|f| f.name.as_str()));
            let near = near.map(|n| format!(", did you mean '{n}'?")).unwrap_or_default();
            return Err(format!("{file}: help or main names '{key}', but {name} has no such key{near}"));
        }
    }
    Ok(made)
}
fn ask(file: &str, text: &str) -> R<Told> {
    let lua = Lua::new();
    let watch = Watch::new(&lua);
    let _call = watch.call();
    let tell: Function = chunk(&lua, "skald/component/words.luau", WORDS).eval()?;
    let rest = lua.create_table()?;
    let hollow: Value = lua.globals().get::<Function>("require")?.call(())?;
    rest.set("__index", lua.create_function(move |_, _: (Table, Value)| Ok(hollow.clone()))?)?;
    lua.globals().set_metatable(Some(rest))?;
    let made: Value = chunk(&lua, file, text).eval()?;
    lua.from_value(tell.call(made)?)
}

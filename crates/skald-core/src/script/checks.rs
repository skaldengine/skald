use super::{
    R, Script,
    access::Shared,
    code,
    error::{bad, clean},
    network,
};
use crate::{assets::Assets, files, scene::SceneDesc, world::World};
use anyhow::{Context, Result};
use mlua::{Lua, LuaSerdeExt, Table, Value, Variadic};
use serde::Deserialize;
use skald_packages::Package;
use std::{cell::RefCell, rc::Rc};

const FILE: &str = "check.luau";
const WRITING: [&str; 5] = ["write", "delete", "forget", "keep", "load"];

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Findings {
    pub wrong: Vec<String>,
    pub models: Vec<(String, String)>,
    pub sounds: Vec<(String, String)>,
    pub effects: Vec<(String, String)>,
}
impl Findings {
    pub fn read(mut v: serde_json::Value) -> serde_json::Result<Self> {
        if let Some(all) = v.as_object_mut() {
            all.retain(|_, v| v.as_object().is_none_or(|o| !o.is_empty()));
        }
        serde_json::from_value(v)
    }
}

pub fn check_of(a: &Assets, p: &Package) -> Result<Option<Findings>> {
    let at = files::within(&p.dir, FILE)?;
    if !files::exists(&at) {
        return Ok(None);
    }
    let name = format!("packages/{}/{FILE}", p.info.name);
    let world = World::empty(a, "check", SceneDesc::default(), 1)?;
    let world: Shared = Rc::new(RefCell::new(world));
    let script = Script::silent(a, &world)?;
    only_reads(&script.lua).map_err(clean)?;
    let text = files::read_to_string(&at)?;
    let found: R<serde_json::Value> = {
        let _call = script.watch.call();
        let answer = code::chunk(&script.lua, &name, &text).eval::<Value>();
        answer.and_then(|v| script.lua.from_value(v))
    };
    let shape = || {
        format!(
            "{name} has to return a table with the lists wrong = {{ \"a sentence\" }} and models, sounds, effects = \
             {{ {{ \"name\", \"file that names it\" }} }}"
        )
    };
    let found =
        found.map_err(clean).map_err(|e| if e.to_string().contains(&name) { e } else { e.context(name.clone()) });
    Findings::read(found?).with_context(shape).map(Some)
}
fn only_reads(lua: &Lua) -> R<()> {
    let refuse = |what: &'static str| lua.create_function(move |_, _: Variadic<Value>| bad::<()>(what));
    let saves: Table = lua.globals().get("_saves")?;
    let no = refuse("check.luau only reads files, it cannot write or load a save. Leave that out of it")?;
    WRITING.iter().try_for_each(|k| saves.set(*k, &no))?;
    network::lift(lua);
    let no = "check.luau cannot use the network. Require only modules in it that do without skald/net";
    lua.globals().set("_net", refuse(no)?)
}

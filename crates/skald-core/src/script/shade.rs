//! `e:shade{ melt = 0.4 }` und `world:shade("ice", { melt = 0.4 })`: Werte für Shader des Spiels, siehe docs/en/shaders.md.
use super::{
    R,
    access::{attempt, with},
    entity::Ent,
    error::{bad, err},
    world::WorldU,
};
use mlua::{Lua, LuaSerdeExt, UserDataMethods, Value};
use skald_render::Shade;

pub(super) fn thing<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("shade", |lua, t, v: Option<Value>| {
        if let Some(s) = values(lua, "e:shade", v)? {
            attempt(lua, |w| w.shade(t.0, s).map_err(|e| err(e.context("e:shade"))))?;
        }
        let now = with(lua, |w| w.get(t.0).and_then(|e| e.shade.clone()))?;
        now.map_or(Ok(Value::Nil), |s| lua.to_value(&*s))
    });
}
pub(super) fn world<M: UserDataMethods<WorldU>>(m: &mut M) {
    m.add_method("shade", |lua, _, (name, v): (String, Option<Value>)| {
        if let Some(s) = values(lua, "world:shade", v)? {
            attempt(lua, |w| w.shade_material(&name, s).map_err(|e| err(e.context("world:shade"))))?;
        }
        let now = with(lua, |w| w.shades.all.get(&name).cloned())?;
        now.map_or(Ok(Value::Nil), |s| lua.to_value(&s))
    });
}
/// `None`: Es war nur eine Frage
pub(super) fn values(lua: &Lua, who: &str, v: Option<Value>) -> R<Option<Shade>> {
    let v = match v {
        None | Some(Value::Nil) => return Ok(None),
        Some(v @ Value::Table(_)) => lua.from_value::<serde_json::Value>(v)?,
        Some(v) => return bad(format!("{who}: expected a table of values, got {}", v.type_name())),
    };
    if v.as_array().is_some_and(|a| a.is_empty()) {
        return Ok(Some(Shade::new()));
    }
    serde_json::from_value(v).map(Some).or_else(|_| {
        bad(format!(
            "{who}: each value has to be a number, true or false, a list of numbers or the name of a texture set"
        ))
    })
}

//! `e:light{ kind = "spot", outer = 30 }`: Lampen an Dingen anlegen, ändern, löschen, ablesen.
use super::{
    access::{attempt, with},
    entity::Ent,
    error::{bad, err},
};
use crate::{scene::LightDesc, world::World};
use anyhow::{Context, Result};
use mlua::{LuaSerdeExt, UserDataMethods, Value};
use serde_json::Value as Json;

pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("light", |lua, t, v: Option<Value>| {
        match v {
            None => {}
            Some(Value::Boolean(false)) => with(lua, |w| w.get_mut(t.0).map_or((), |e| e.light = None))?,
            Some(v @ Value::Table(_)) => {
                let v: Json = lua.from_value(v)?;
                attempt(lua, |w| change(w, t.0, v).map_err(err))?;
            }
            Some(v) => return bad(format!("e:light: expected a table or false, got {}", v.type_name())),
        }
        // Erst lesen, dann in Luau bauen: Die Welt darf dabei nicht belegt sein
        let now = with(lua, |w| w.get(t.0).and_then(|e| e.light.as_ref()).map(serde_json::to_value))?;
        now.map_or(Ok(Value::Nil), |j| lua.to_value(&j.map_err(mlua::Error::external)?))
    });
}
/// Nur die genannten Werte ersetzen
pub(super) fn change(w: &mut World, id: u32, v: Json) -> Result<()> {
    let Some(e) = w.get(id) else { return Ok(()) };
    let mut j = serde_json::to_value(e.light.clone().unwrap_or_default())?;
    if let (Some(o), Json::Object(v)) = (j.as_object_mut(), v) {
        o.extend(v);
    }
    let l: LightDesc = serde_json::from_value(j).context("e:light")?;
    l.check("e:light", !e.model.is_empty() && e.char.is_none(), &w.pictures)?;
    w.get_mut(id).unwrap().light = Some(l);
    Ok(())
}

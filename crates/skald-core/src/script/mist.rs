use super::{
    access::{attempt, with},
    entity::Ent,
    error::{bad, err},
};
use crate::{scene::EntityDesc, world::World};
use anyhow::{Context, Result};
use mlua::{LuaSerdeExt, UserDataMethods, Value};
use serde_json::Value as Json;

pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("mist", |lua, t, v: Option<Value>| {
        match v {
            None => {}
            Some(Value::Boolean(false)) => with(lua, |w| w.get_mut(t.0).map_or((), |e| e.mist = None))?,
            Some(v @ Value::Table(_)) => {
                let v: Json = lua.from_value(v)?;
                attempt(lua, |w| change(w, t.0, v).map_err(err))?;
            }
            Some(v) => return bad(format!("e:mist: expected a table or false, got {}", v.type_name())),
        }
        let now = with(lua, |w| w.get(t.0).and_then(|e| e.mist))?;
        now.map_or(Ok(Value::Nil), |m| lua.to_value(&m))
    });
}
fn change(w: &mut World, id: u32, v: Json) -> Result<()> {
    let Some(e) = w.get(id) else { return Ok(()) };
    let mut j = serde_json::to_value(e.mist.unwrap_or_default())?;
    if let (Some(o), Json::Object(v)) = (j.as_object_mut(), v) {
        o.extend(v);
    }
    let mist = Some(serde_json::from_value(j).context("e:mist")?);
    w.check_mist(&EntityDesc { mist, ..Default::default() })?;
    w.get_mut(id).into_iter().for_each(|e| e.mist = mist);
    Ok(())
}

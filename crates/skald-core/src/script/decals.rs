//! `fx:decal`, `fx:fade_decal` und `fx:clear_decals`: Blut, Ruß, Risse, Runen auf Boden, Wänden und Figuren.
use super::{access::attempt, access::with, entity::Ent, error::err};
use crate::scene::DecalDesc;
use mlua::{LuaSerdeExt, Table, UserData, UserDataMethods, Value};

/// Was ein Wischer braucht
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Sweep {
    reach: [f32; 2],
    swing: [f32; 2],
}
/// `blade:wiper(pane, { reach, swing })`, ohne Scheibe hört er auf
pub(super) fn wiper<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("wiper", |lua, t, (pane, v): (Option<Ent>, Option<Value>)| {
        let Some(pane) = pane else { return with(lua, |w| w.stop_wiper(t.0)) };
        let s: Sweep = lua.from_value(v.unwrap_or(Value::Nil))?;
        attempt(lua, |w| w.wiper(t.0, pane.0, s.reach, s.swing).map_err(err))
    });
}

pub(super) fn methods<T: UserData, M: UserDataMethods<T>>(m: &mut M) {
    m.add_method("decal", |lua, _, t: Table| {
        let on: Option<Ent> = t.get("on")?;
        t.set("on", Value::Nil)?;
        let d: mlua::Result<DecalDesc> = lua.from_value(Value::Table(t.clone()));
        t.set("on", on)?;
        let d = d?;
        attempt(lua, |w| w.decal(&d, on.map(|e| e.0)).map_err(err))
    });
    m.add_method("fade_decal", |lua, _, (id, s): (u32, Option<f32>)| {
        with(lua, |w| w.fade_decals(Some(id), s.unwrap_or(1.0)))
    });
    m.add_method("decal_count", |lua, _, ()| with(lua, |w| w.decal_count()));
    m.add_method("clear_decals", |lua, _, (s, on): (Option<f32>, Option<Ent>)| {
        let s = s.unwrap_or(0.0);
        with(lua, |w| match on {
            Some(e) => w.wash(e.0, s),
            None => w.fade_decals(None, s),
        })
    });
}

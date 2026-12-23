//! `cam`: Kamera setzen, schneiden, wackeln lassen.
use super::{
    R,
    access::{V3, attempt, with},
    entity::Ent,
    error::{bad, err},
};
use crate::world::merge;
use mlua::{FromLua, IntoLua, Lua, LuaSerdeExt, UserData, UserDataFields, UserDataMethods, Value};
use skald_render::Camera;

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("cam", CamU)
}
struct CamU;
impl UserData for CamU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        value(f, "pos", |c| V3(c.pos), |c, v| c.pos = v.0);
        value(f, "target", |c| V3(c.target), |c, v| c.target = v.0);
        value(f, "fov", |c| c.fov, |c, v| c.fov = v);
        value(f, "roll", |c| c.roll, |c, v| c.roll = v);
        value(f, "focus", |c| c.focus, |c, v| c.focus = v);
        f.add_field_method_get("lens", |lua, _| lua.to_value(&with(lua, |w| w.cam.lens)?));
        // Nur was in der Tabelle steht, ändert sich
        f.add_field_method_set("lens", |lua, _, v: Value| {
            let mut j = serde_json::to_value(with(lua, |w| w.cam.lens)?).map_err(mlua::Error::external)?;
            merge(&mut j, lua.from_value(v)?);
            let l = serde_json::from_value(j).map_err(|e| mlua::Error::runtime(format!("cam.lens: {e}")))?;
            with(lua, |w| w.cam.lens = l)
        });
        value(f, "aperture", |c| c.aperture, |c, v| c.aperture = v);
        value(f, "sway", |c| c.sway, |c, v| c.sway = v);
        value(f, "squeeze", |c| c.lens.squeeze, |c, v| c.lens.squeeze = v.clamp(1.0, 2.5));
        value(f, "see_through", |c| c.see_through, |c, v| c.see_through = v);
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("cut", |lua, _, ()| with(lua, |w| w.cut = true));
        // Scharf auf ein Ding, "name" oder "name:knochen". Ohne Ding gilt wieder cam.focus
        m.add_method("focus_on", |lua, _, (who, secs): (Value, Option<f32>)| {
            let secs = secs.unwrap_or(0.0);
            attempt(lua, |w| match who {
                Value::Nil => {
                    w.cam.focus = w.focus();
                    w.sight = None;
                    Ok(())
                }
                Value::String(n) => w.focus_on_name(&n.to_str()?, secs).map_err(err),
                Value::UserData(u) => w.focus_on(u.borrow::<Ent>()?.0, "", secs).map_err(err),
                v => bad(format!("cam:focus_on: expected a name or an entity, got {}", v.type_name())),
            })
        });
        m.add_method("shake", |lua, _, a: f32| with(lua, |w| w.shake(a)));
    }
}
fn value<F: UserDataFields<CamU>, T: FromLua + IntoLua + 'static>(
    f: &mut F,
    name: &'static str,
    get: fn(&Camera) -> T,
    set: fn(&mut Camera, T),
) {
    f.add_field_method_get(name, move |lua, _| with(lua, |w| get(&w.cam)));
    f.add_field_method_set(name, move |lua, _, v: T| with(lua, |w| set(&mut w.cam, v)));
}

//! `cam`: Kamera setzen, schneiden, wackeln lassen, den Bildschirm teilen.
use super::{
    R,
    access::{V3, attempt, table_or, with},
    entity::Ent,
    error::{bad, err},
};
use crate::world::{Layout, MOST, World, merge};
use mlua::{AnyUserData, FromLua, IntoLua, Lua, LuaSerdeExt, Table, UserData, UserDataFields, UserDataMethods, Value};
use serde::Deserialize;
use skald_render::Camera;

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("cam", CamU(0, true))
}
/// Kamera eines Bildes, ab 0. Endet die Teilung, meldet sie das, statt still die erste zu bewegen.
/// Das zweite: `cam` selbst steht auch für alle zusammen, `cam:view(1)` nur für das erste Bild
struct CamU(usize, bool);

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct SplitOpts {
    layout: String,
    gap: f32,
}
impl Default for SplitOpts {
    fn default() -> Self {
        Self { layout: "auto".into(), gap: 4.0 }
    }
}
/// Nummer aus dem Skript, ab 1, in die eigene
pub(super) fn view_number(w: &World, n: Option<usize>) -> R<usize> {
    let (n, all) = (n.unwrap_or(1), w.panes.count());
    if n == 0 || n > all {
        return bad(format!("there is no view {n}, the screen has {all}, see cam:split"));
    }
    Ok(n - 1)
}
fn eye<T>(lua: &Lua, k: usize, f: impl FnOnce(&mut Camera) -> T) -> R<T> {
    attempt(lua, |w| {
        view_number(w, Some(k + 1))?;
        Ok(f(w.cam_of(k).unwrap()))
    })
}
impl UserData for CamU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        value(f, "pos", |c| V3(c.pos), |c, v| c.pos = v.0);
        value(f, "target", |c| V3(c.target), |c, v| c.target = v.0);
        value(f, "fov", |c| c.fov, |c, v| c.fov = v);
        value(f, "roll", |c| c.roll, |c, v| c.roll = v);
        value(f, "focus", |c| c.focus, |c, v| c.focus = v);
        f.add_field_method_get("lens", |lua, c| lua.to_value(&eye(lua, c.0, |c| c.lens)?));
        // Nur was in der Tabelle steht, ändert sich
        f.add_field_method_set("lens", |lua, c, v: Value| {
            let mut j = serde_json::to_value(eye(lua, c.0, |c| c.lens)?).map_err(mlua::Error::external)?;
            merge(&mut j, lua.from_value(v)?);
            let l = serde_json::from_value(j).map_err(|e| mlua::Error::runtime(format!("cam.lens: {e}")))?;
            eye(lua, c.0, |c| c.lens = l)
        });
        value(f, "aperture", |c| c.aperture, |c, v| c.aperture = v);
        value(f, "sway", |c| c.sway, |c, v| c.sway = v);
        value(f, "squeeze", |c| c.lens.squeeze, |c, v| c.lens.squeeze = v.clamp(1.0, 2.5));
        value(f, "see_through", |c| c.see_through, |c, v| c.see_through = v);
        // Wie viele Bilder der Bildschirm gerade zeigt
        f.add_field_method_get("views", |lua, _| with(lua, |w| w.panes.count()));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("cut", |lua, c, ()| with(lua, |w| w.cut_view(c.0)));
        m.add_method("split", |lua, _, (n, o): (usize, Option<Table>)| {
            let o: SplitOpts = table_or(lua, o)?;
            let Some(l) = Layout::of(&o.layout) else {
                return bad(format!("cam:split: layout is '{}', use one of {}", o.layout, Layout::NAMES.join(", ")));
            };
            if !(1..=MOST).contains(&n) {
                return bad(format!("cam:split: {n} views are not possible, use 1 to {MOST}"));
            }
            with(lua, |w| w.split(n, l, o.gap.max(0.0)))
        });
        m.add_method("view", |lua, _, n: usize| attempt(lua, |w| view_number(w, Some(n)).map(|k| CamU(k, false))));
        // Diese Kamera zeigt das Ding nicht. Schatten und Spiegelbild bleiben
        m.add_method("hide", |lua, c, (e, on): (AnyUserData, Option<bool>)| {
            let id = e.borrow::<Ent>()?.0;
            with(lua, |w| w.panes.hide(id, c.0, on.unwrap_or(true)))
        });
        // Scharf auf ein Ding, "name" oder "name:knochen". Ohne Ding gilt wieder cam.focus
        m.add_method("focus_on", |lua, c, (who, secs): (Value, Option<f32>)| {
            let secs = secs.unwrap_or(0.0);
            if c.0 > 0 {
                return bad("cam:focus_on works for the first view only, set the focus of the others in metres");
            }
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
        m.add_method("shake", |lua, c, a: f32| with(lua, |w| if c.1 { w.shake(a) } else { w.shake_view(c.0, a) }));
    }
}
fn value<F: UserDataFields<CamU>, T: FromLua + IntoLua + 'static>(
    f: &mut F,
    name: &'static str,
    get: fn(&Camera) -> T,
    set: fn(&mut Camera, T),
) {
    f.add_field_method_get(name, move |lua, c| eye(lua, c.0, |c| get(c)));
    f.add_field_method_set(name, move |lua, c, v: T| eye(lua, c.0, |c| set(c, v)));
}

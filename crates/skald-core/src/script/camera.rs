//! `cam`: Kamera setzen, schneiden, wackeln lassen.
use super::{
    R,
    access::{V3, with},
};
use mlua::{FromLua, IntoLua, Lua, UserData, UserDataFields, UserDataMethods};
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
        value(f, "aperture", |c| c.aperture, |c, v| c.aperture = v);
        value(f, "sway", |c| c.sway, |c, v| c.sway = v);
        value(f, "squeeze", |c| c.squeeze, |c, v| c.squeeze = v.clamp(1.0, 2.5));
        value(f, "see_through", |c| c.see_through, |c, v| c.see_through = v);
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("cut", |lua, _, ()| with(lua, |w| w.cut = true));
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

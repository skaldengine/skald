use super::{R, access::with, error::bad, quick};
use mlua::{Lua, UserData, UserDataFields, UserDataMethods};

pub(super) fn register(lua: &Lua) -> R<()> {
    let time = lua.create_userdata(TimeU)?;
    quick::clock(lua, &time)?;
    lua.globals().set("time", time)
}
pub(super) struct TimeU;
impl UserData for TimeU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("now", |lua, _| with(lua, |w| w.time));
        f.add_field_method_get("dt", |lua, _| with(lua, |w| w.dt));
        f.add_field_method_get("real_dt", |lua, _| with(lua, |w| w.input.dt.min(0.05)));
        f.add_field_method_get("scale", |lua, _| with(lua, |w| w.time_scale));
        f.add_field_method_set("scale", |lua, _, v: f32| {
            if v.is_nan() {
                return bad("time.scale has to be a number: something was divided by zero");
            }
            with(lua, |w| w.time_scale = v.clamp(0.0, 4.0))
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("hitstop", |lua, _, s: f32| with(lua, |w| w.hitstop = w.hitstop.max(s)));
    }
}

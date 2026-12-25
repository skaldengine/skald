use super::{
    access::{V3, with},
    entity::Ent,
    world::WorldU,
};
use mlua::{UserDataFields, UserDataMethods};

pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    f.add_field_method_get("burning", |lua, t| {
        with(lua, |w| w.fires.get(t.0).filter(|b| b.lit).map_or(0.0, |b| b.power))
    });
    f.add_field_method_get("burnt", |lua, t| with(lua, |w| w.fires.get(t.0).map_or(0.0, |b| b.burnt)));
    f.add_field_method_set("burnt", |lua, t, v: f32| with(lua, |w| w.set_burnt(t.0, v)));
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("ignite", |lua, t, at: Option<V3>| with(lua, |w| w.ignite(t.0, at.map(|p| p.0))));
    m.add_method("extinguish", |lua, t, ()| with(lua, |w| w.put_out(t.0)));
}
pub(super) fn world<M: UserDataMethods<WorldU>>(m: &mut M) {
    m.add_method("heat", |lua, _, (at, radius, secs): (V3, f32, Option<f32>)| {
        with(lua, |w| w.scorch(at.0, radius, secs.unwrap_or(4.0)))
    });
    m.add_method("heat_at", |lua, _, at: V3| with(lua, |w| w.heat_at(at.0)));
    m.add_method("quench", |lua, _, (at, radius, much): (V3, f32, Option<f32>)| {
        with(lua, |w| w.quench(at.0, radius, much.unwrap_or(1.0)))
    });
}

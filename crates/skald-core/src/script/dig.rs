//! Der Boden im Skript: `world:dig(pos, radius, depth, { flat, rim, level })` und `world:dug(pos)`.
use super::{
    access::{V3, attempt, table_or, with},
    error::err,
    world::WorldU,
};
use glam::Vec3Swizzles;
use mlua::{Table, UserDataMethods};
use serde::Deserialize;
use skald_land::Dig;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Shape {
    flat: f32,
    rim: f32,
    level: Option<f32>,
}
pub(super) fn soil<M: UserDataMethods<WorldU>>(m: &mut M) {
    // Kubikmeter, die nun fehlen. Aufgeschüttet wird mit negativer Tiefe, dann ist auch die Antwort negativ
    m.add_method("dig", |lua, _, (at, radius, depth, o): (V3, f32, f32, Option<Table>)| {
        let Shape { flat, rim, level } = table_or(lua, o)?;
        attempt(lua, |w| w.dig(Dig { at: at.0.xz(), radius, depth, flat, rim, level }).map_err(err))
    });
    m.add_method("dug", |lua, _, at: V3| with(lua, |w| w.dug().map_or(0.0, |d| d.at(at.0.xz()))));
}

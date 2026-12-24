//! `_chart`: Karten malen und Nebel darüber legen. Skripte benutzen den Baustein `skald/map`, der darauf aufbaut.
use super::{
    R,
    access::{attempt, table_or, with},
    error::err,
};
use crate::chart::{self, ChartDesc};
use mlua::{Lua, Table};

pub(super) fn register(lua: &Lua) -> R<()> {
    let t = lua.create_table()?;
    // Breite und Höhe des Bildes, danach zeigt es `ui:image("chart:" .. name, …)`
    t.set(
        "draw",
        lua.create_function(|lua, (name, o): (String, Option<Table>)| {
            let d: ChartDesc = table_or(lua, o)?;
            attempt(lua, |w| chart::draw(w, &name, &d).map(|s| (s[0], s[1])).map_err(err))
        })?,
    )?;
    t.set(
        "fog",
        lua.create_function(|lua, (name, rows, color): (String, Vec<String>, [f32; 4])| {
            attempt(lua, |w| chart::fog(&mut w.charts, &name, &rows, color).map_err(err))
        })?,
    )?;
    t.set("has", lua.create_function(|lua, n: String| with(lua, |w| w.charts.contains_key(&n)))?)?;
    lua.globals().set("_chart", t)
}

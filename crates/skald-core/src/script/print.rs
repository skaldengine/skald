//! `print`: Ausgabe ins Protokoll und in die Dev-Anzeige.
use super::{R, access::with};
use mlua::{Function, Lua, MultiValue};

/// So viele Zeilen bleiben für die Dev-Anzeige stehen
const LINES: usize = 200;

pub(super) fn register(lua: &Lua) -> R<()> {
    let print = lua.create_function(|lua, v: MultiValue| {
        let t = lua.globals().get::<Function>("tostring")?;
        let s = v.into_iter().map(|v| t.call::<String>(v)).collect::<R<Vec<_>>>()?.join(" ");
        log::info!("[script] {s}");
        say(lua, s)
    })?;
    lua.globals().set("print", print)
}
pub(super) fn say(lua: &Lua, line: String) -> R<()> {
    with(lua, |w| {
        w.log.push(line);
        let n = w.log.len();
        if n > LINES {
            w.log.drain(..n - LINES);
        }
    })
}

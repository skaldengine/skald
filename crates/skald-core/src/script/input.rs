//! `input`: Bewegung, Blick und Tasten.
use super::{R, access::with, error::bad};
use crate::input::{ACTIONS, Input};
use mlua::{Lua, UserData, UserDataFields, UserDataMethods};

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("input", InputU)
}
struct InputU;
impl UserData for InputU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("x", |lua, _| with(lua, |w| w.input.mv.x));
        f.add_field_method_get("y", |lua, _| with(lua, |w| w.input.mv.y));
        f.add_field_method_get("look_x", |lua, _| with(lua, |w| w.input.look.x));
        f.add_field_method_get("look_y", |lua, _| with(lua, |w| w.input.look.y));
        f.add_field_method_get("pad", |lua, _| with(lua, |w| w.input.pad));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("pressed", |lua, _, n: String| {
            let b = bit(&n)?;
            with(lua, |w| w.pressed(b))
        });
        m.add_method("down", |lua, _, n: String| {
            let b = bit(&n)?;
            with(lua, |w| w.input.down & !w.muted & b != 0)
        });
        // Taste verbrauchen: danach meldet pressed() in diesem Bild nichts mehr
        // Ohne Namen alles, auch Bewegung und Blick: für Menüs, die über dem Spiel liegen
        m.add_method("consume", |lua, _, n: Option<String>| {
            let b = n.map(|n| bit(&n)).transpose()?;
            with(lua, |w| match b {
                Some(b) => w.last_down |= b,
                None => {
                    (w.last_down, w.muted) = (u16::MAX, u16::MAX);
                    (w.input.mv, w.input.look) = Default::default();
                }
            })
        });
    }
}
fn bit(n: &str) -> R<u16> {
    match Input::action(n) {
        Some(b) => Ok(b),
        None => bad(format!("Unknown action '{n}'. Available: {}", ACTIONS.join(", "))),
    }
}

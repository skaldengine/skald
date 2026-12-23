//! `input`: Bewegung, Blick, Tasten, Zeiger und Vibration.
use super::{
    R,
    access::{attempt, with},
    error::bad,
};
use crate::{input::Bits, settings::Rumble, world::World};
use mlua::{Lua, UserData, UserDataFields, UserDataMethods};

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("input", InputU)
}
struct InputU;
impl UserData for InputU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("x", |lua, _| with(lua, |w| open(w, w.input.mv.x)));
        f.add_field_method_get("y", |lua, _| with(lua, |w| open(w, w.input.mv.y)));
        f.add_field_method_get("look_x", |lua, _| with(lua, |w| open(w, w.input.look.x)));
        f.add_field_method_get("look_y", |lua, _| with(lua, |w| open(w, w.input.look.y)));
        f.add_field_method_get("pad", |lua, _| with(lua, |w| w.input.pad));
        // Mauszeiger in Pixeln bei 1080 Zeilen, nil ohne sichtbaren Zeiger
        f.add_field_method_get("pointer_x", |lua, _| with(lua, |w| w.input.at.map(|p| p.x)));
        f.add_field_method_get("pointer_y", |lua, _| with(lua, |w| w.input.at.map(|p| p.y)));
        f.add_field_method_get("wheel", |lua, _| with(lua, |w| open(w, w.input.wheel)));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("pressed", |lua, _, n: String| attempt(lua, |w| bit(w, &n).map(|b| w.pressed(b))));
        m.add_method("down", |lua, _, n: String| {
            attempt(lua, |w| bit(w, &n).map(|b| w.input.down & !w.muted & b != 0 && !w.desk.seized))
        });
        // Taste verbrauchen: danach meldet pressed() in diesem Bild nichts mehr
        // Ohne Namen alles, auch Bewegung und Blick: für Menüs, die über dem Spiel liegen
        m.add_method("consume", |lua, _, n: Option<String>| {
            attempt(lua, |w| {
                match n {
                    Some(n) => w.last_down |= bit(w, &n)?,
                    None => seize(w),
                }
                Ok(())
            })
        });
        // Alles an sich nehmen: für den Rest dieses Bildes sieht das Spiel keine Eingabe. Für Menüs
        m.add_method("seize", |lua, _, ()| with(lua, seize));
        // Stufenlos von 0 bis 1, bei gewöhnlichen Handlungen 0 oder 1
        m.add_method("value", |lua, _, n: String| {
            attempt(lua, |w| {
                let b = bit(w, &n)?;
                let k = w.desk.settings.actions.pull(&n);
                Ok(open(w, k.map_or((w.input.down & b != 0) as u32 as f32, |k| w.input.pull[k])))
            })
        });
        // Mauszeiger zeigen statt den Blick zu drehen
        m.add_method("cursor", |lua, _, on: bool| with(lua, |w| w.desk.cursor = on));
        m.add_method("rumble", |lua, _, (strong, weak, secs): (f32, Option<f32>, Option<f32>)| {
            let r = Rumble { strong, weak: weak.unwrap_or(strong), secs: secs.unwrap_or(0.15).clamp(0.0, 5.0) };
            with(lua, |w| w.desk.rumble.push(r))
        });
    }
}
/// Bis zum nächsten Bild gibt es keine Eingabe mehr
fn seize(w: &mut World) {
    w.desk.seized = true;
    (w.last_down, w.muted) = (Bits::MAX, Bits::MAX);
    (w.input.mv, w.input.look) = Default::default();
}
/// Achse, solange kein Menü die Eingabe hat
fn open(w: &World, v: f32) -> f32 {
    if w.desk.seized { 0.0 } else { v }
}
fn bit(w: &World, n: &str) -> R<Bits> {
    w.desk.settings.actions.bit(n).or_else(|e| bad(e.to_string()))
}

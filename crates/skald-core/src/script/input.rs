//! `input`: Bewegung, Blick, Tasten, Zeiger und Vibration. `input:device(name)` ist dasselbe für ein einzelnes Gerät.
use super::{
    R,
    access::{attempt, with},
    error::bad,
};
use crate::{
    input::{Bits, SEATS, Seat},
    settings::Rumble,
    world::World,
};
use glam::Vec2;
use mlua::{BorrowedStr, Lua, UserData, UserDataFields, UserDataMethods};

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("input", InputU(None))
}
/// Alle Geräte zusammen oder der Platz eines einzelnen
pub(super) struct InputU(Option<usize>);
impl InputU {
    fn seat(&self, w: &World) -> Seat {
        match (self.0, &w.input.seats) {
            (None, _) => {
                let i = &w.input;
                Seat { here: true, mv: i.mv, look: i.look, down: i.down, pull: i.pull }
            }
            (Some(k), Some(s)) => s[k],
            _ => Seat::default(),
        }
    }
    fn before(&self, w: &World) -> Bits {
        self.0.map_or(w.last_down, |k| w.seat_last[k])
    }
    /// Ab jetzt nicht mehr gedrückt
    fn eat(&self, w: &mut World, b: Bits) {
        match self.0 {
            None => {
                w.last_down |= b;
                w.seat_last.iter_mut().for_each(|s| *s |= b);
            }
            Some(k) => w.seat_last[k] |= b,
        }
    }
}
impl UserData for InputU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("x", |lua, t| with(lua, |w| open(w, t.seat(w).mv.x)));
        f.add_field_method_get("y", |lua, t| with(lua, |w| open(w, t.seat(w).mv.y)));
        f.add_field_method_get("look_x", |lua, t| with(lua, |w| open(w, t.seat(w).look.x)));
        f.add_field_method_get("look_y", |lua, t| with(lua, |w| open(w, t.seat(w).look.y)));
        f.add_field_method_get("pad", |lua, t| with(lua, |w| t.0.map_or(w.input.pad, |k| k > 1)));
        // Mauszeiger in Pixeln bei 1080 Zeilen, nil ohne sichtbaren Zeiger
        f.add_field_method_get("pointer_x", |lua, t| with(lua, |w| pointer(w, t).map(|p| p.x)));
        f.add_field_method_get("pointer_y", |lua, t| with(lua, |w| pointer(w, t).map(|p| p.y)));
        f.add_field_method_get("wheel", |lua, t| {
            with(lua, |w| if t.0.is_none_or(|k| k == 0) { open(w, w.input.wheel) } else { 0.0 })
        });
        // Nur bei einzelnen Geräten von Belang
        f.add_field_method_get("id", |_, t| Ok(t.0.map(|k| SEATS[k])));
        f.add_field_method_get("connected", |lua, t| with(lua, |w| t.seat(w).here));
        f.add_field_method_get("name", |lua, t| {
            with(lua, |w| match t.0 {
                Some(k) if k > 1 => Some(w.desk.pads[k - 2].clone()),
                k => k.map(|_| "Keyboard".into()),
            })
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("pressed", |lua, t, n: BorrowedStr| {
            attempt(lua, |w| bit(w, &n).map(|b| t.seat(w).down & b != 0 && t.before(w) & b == 0))
        });
        m.add_method("down", |lua, t, n: BorrowedStr| {
            attempt(lua, |w| bit(w, &n).map(|b| t.seat(w).down & !w.muted & b != 0 && !w.desk.seized))
        });
        // Taste verbrauchen: danach meldet pressed() in diesem Bild nichts mehr
        // Ohne Namen alles, auch Bewegung und Blick: für Menüs, die über dem Spiel liegen
        m.add_method("consume", |lua, t, n: Option<BorrowedStr>| {
            attempt(lua, |w| {
                match n {
                    Some(n) => {
                        let b = bit(w, &n)?;
                        t.eat(w, b)
                    }
                    None => seize(w),
                }
                Ok(())
            })
        });
        // Alles an sich nehmen: für den Rest dieses Bildes sieht das Spiel keine Eingabe. Für Menüs
        m.add_method("seize", |lua, _, ()| with(lua, seize));
        // Stufenlos von 0 bis 1, bei gewöhnlichen Handlungen 0 oder 1
        m.add_method("value", |lua, t, n: BorrowedStr| {
            attempt(lua, |w| {
                let (b, s) = (bit(w, &n)?, t.seat(w));
                let k = w.desk.settings.actions.pull(&n);
                Ok(open(w, k.map_or((s.down & b != 0) as u32 as f32, |k| s.pull[k])))
            })
        });
        // Jedes Gerät einzeln: von da an liefert das Fenster beides
        m.add_method("apart", |lua, _, on: Option<bool>| with(lua, |w| w.desk.apart = on.unwrap_or(true)));
        m.add_method("device", |lua, _, n: String| match Seat::index(&n) {
            Some(k) => {
                with(lua, |w| w.desk.apart = true)?;
                Ok(InputU(Some(k)))
            }
            None => bad(format!("input:device: '{n}' is not a device. Allowed: {}", SEATS.join(", "))),
        });
        // Mauszeiger zeigen statt den Blick zu drehen
        m.add_method("cursor", |lua, _, on: bool| with(lua, |w| w.desk.cursor = on));
        m.add_method("rumble", |lua, t, (strong, weak, secs): (f32, Option<f32>, Option<f32>)| {
            let pad = match t.0 {
                None => None,
                Some(k) if k > 1 => Some(k as u8 - 2),
                Some(_) => return Ok(()),
            };
            // Kein `clamp`: Es ließe durch, was keine Zahl ist, und daraus wird keine Dauer
            let r = Rumble { strong, weak: weak.unwrap_or(strong), secs: secs.unwrap_or(0.15).max(0.0).min(5.0), pad };
            // Ein Server oder ein Lauf ohne Fenster holt nie etwas davon ab
            with(lua, |w| {
                if w.desk.rumble.len() < 64 {
                    w.desk.rumble.push(r)
                }
            })
        });
    }
}
/// Den Zeiger bewegt die Maus, und die gehört zur ersten Tastatur
fn pointer(w: &World, t: &InputU) -> Option<Vec2> {
    w.input.at.filter(|_| t.0.is_none_or(|k| k == 0))
}
/// Bis zum nächsten Bild gibt es keine Eingabe mehr
fn seize(w: &mut World) {
    w.desk.seized = true;
    (w.last_down, w.muted) = (Bits::MAX, Bits::MAX);
    w.seat_last = [Bits::MAX; SEATS.len()];
    (w.input.mv, w.input.look) = Default::default();
}
/// Achse, solange kein Menü die Eingabe hat
fn open(w: &World, v: f32) -> f32 {
    if w.desk.seized { 0.0 } else { v }
}
fn bit(w: &World, n: &str) -> R<Bits> {
    w.desk.settings.actions.bit(n).or_else(|e| bad(e.to_string()))
}

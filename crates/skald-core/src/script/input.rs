use super::{
    R,
    access::{attempt, with},
    error::bad,
    presses,
};
use crate::{
    input::{Bits, Device, Force, SEATS, Seat},
    settings::Rumble,
    world::World,
};
use glam::Vec2;
use mlua::{BorrowedStr, Lua, Table, UserData, UserDataFields, UserDataMethods, Value};
use std::collections::BTreeMap;

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("input", InputU(None))
}
pub(super) struct InputU(Option<usize>);
impl InputU {
    fn seat(&self, w: &World) -> Seat {
        match (self.0, &w.input.seats) {
            (None, _) => w.input.seat(),
            (Some(k), Some(s)) => s[k],
            _ => Seat::default(),
        }
    }
    fn before(&self, w: &World) -> Bits {
        self.0.map_or(w.last_down, |k| w.seat_last[k])
    }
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
        f.add_field_method_get("last", |lua, t| {
            with(lua, |w| match t.0 {
                None => w.input.last().name(),
                Some(k) if k < 2 => Device::Keys.name(),
                Some(k) if !w.desk.wheel.is_empty() && w.desk.pads[k - 2] == w.desk.wheel => Device::Wheel.name(),
                Some(_) => Device::Pad.name(),
            })
        });
        f.add_field_method_get("touch", |lua, t| with(lua, |w| t.0.is_none() && w.input.touch));
        f.add_field_method_get("pointer_x", |lua, t| with(lua, |w| pointer(w, t).map(|p| p.x)));
        f.add_field_method_get("pointer_y", |lua, t| with(lua, |w| pointer(w, t).map(|p| p.y)));
        f.add_field_method_get("wheel", |lua, t| {
            with(lua, |w| if t.0.is_none_or(|k| k == 0) { open(w, w.input.wheel) } else { 0.0 })
        });
        f.add_field_method_get("steers", |lua, t| with(lua, |w| t.seat(w).steer.is_some()));
        f.add_field_method_get("steer", |lua, t| with(lua, |w| turned(w, t).map(|s| s.0)));
        f.add_field_method_get("steer_degrees", |lua, t| with(lua, |w| turned(w, t)?.1.map(|d| d[0])));
        f.add_field_method_get("steer_range", |lua, t| with(lua, |w| turned(w, t)?.1.map(|d| d[1])));
        f.add_field_method_get("wheel_force", |lua, _| {
            with(lua, |w| {
                let f = w.desk.force.iter().flatten().next()?;
                Some(BTreeMap::from([
                    ("torque", f.torque),
                    ("damper", f.damper),
                    ("shake", f.shake),
                    ("shake_hz", f.shake_hz),
                ]))
            })
        });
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
            let (b, hit, closed) = attempt(lua, |w| {
                let b = bit(w, &n)?;
                Ok((b, t.seat(w).down & b != 0 && t.before(w) & b == 0, w.desk.seized))
            })?;
            presses::hear(lua, b, hit, closed);
            Ok(hit)
        });
        m.add_method("down", |lua, t, n: BorrowedStr| {
            let (b, hit, closed) = attempt(lua, |w| {
                let b = bit(w, &n)?;
                Ok((b, t.seat(w).down & !w.muted & b != 0 && !w.desk.seized, w.desk.seized))
            })?;
            presses::hear(lua, b, hit, closed);
            Ok(hit)
        });
        m.add_method("answer", |lua, _, (n, took, why): (String, bool, Value)| presses::answer(lua, &n, took, why));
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
        m.add_method("seize", |lua, _, ()| with(lua, seize));
        m.add_method("value", |lua, t, n: BorrowedStr| {
            attempt(lua, |w| {
                let (b, s) = (bit(w, &n)?, t.seat(w));
                let k = w.desk.settings.actions.pull(&n);
                Ok(open(w, k.map_or((s.down & b != 0) as u32 as f32, |k| s.pull[k])))
            })
        });
        m.add_method("apart", |lua, _, on: Option<bool>| with(lua, |w| w.desk.apart = on.unwrap_or(true)));
        m.add_method("device", |lua, _, n: String| match Seat::index(&n) {
            Some(k) => {
                with(lua, |w| w.desk.apart = true)?;
                Ok(InputU(Some(k)))
            }
            None => bad(format!("input:device: '{n}' is not a device. Allowed: {}", SEATS.join(", "))),
        });
        m.add_method("cursor", |lua, _, on: bool| with(lua, |w| w.desk.cursor = on));
        m.add_method("force", |lua, _, t: Option<Table>| {
            let f = t.map(force).transpose()?;
            with(lua, |w| w.desk.force[0] = f)
        });
        m.add_method("rumble", |lua, t, (strong, weak, secs): (f32, Option<f32>, Option<f32>)| {
            let pad = match t.0 {
                None => None,
                Some(k) if k > 1 => Some(k as u8 - 2),
                Some(_) => return Ok(()),
            };
            let r = Rumble { strong, weak: weak.unwrap_or(strong), secs: secs.unwrap_or(0.15).max(0.0).min(5.0), pad };
            with(lua, |w| {
                if w.desk.rumble.len() < 64 {
                    w.desk.rumble.push(r)
                }
            })
        });
    }
}
fn force(t: Table) -> R<Force> {
    let known = ["torque", "damper", "shake", "shake_hz"];
    for pair in t.pairs::<String, f32>() {
        let k = pair?.0;
        if !known.contains(&&k[..]) {
            return bad(format!("input:force: '{k}' is unknown. Allowed: {}", known.join(", ")));
        }
    }
    let n = |k: &str| t.get::<Option<f32>>(k).map(|v| v.unwrap_or(0.0));
    let f = Force { torque: n("torque")?, damper: n("damper")?, shake: n("shake")?, shake_hz: n("shake_hz")? };
    Ok(f.safe())
}
fn turned(w: &World, t: &InputU) -> Option<(f32, Option<[f32; 2]>)> {
    let s = t.seat(w);
    Some((s.steer.filter(|_| !w.desk.seized)?, s.steer_turn))
}
fn pointer(w: &World, t: &InputU) -> Option<Vec2> {
    w.input.at.filter(|_| t.0.is_none_or(|k| k == 0))
}
fn seize(w: &mut World) {
    w.desk.seized = true;
    (w.last_down, w.muted) = (Bits::MAX, Bits::MAX);
    w.seat_last = [Bits::MAX; SEATS.len()];
    (w.input.mv, w.input.look, w.desk.force) = Default::default();
}
fn open(w: &World, v: f32) -> f32 {
    if w.desk.seized { 0.0 } else { v }
}
fn bit(w: &World, n: &str) -> R<Bits> {
    w.desk.settings.actions.bit(n).or_else(|e| bad(e.to_string()))
}

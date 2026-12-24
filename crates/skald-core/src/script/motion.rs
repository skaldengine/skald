//! Was ein Skript mit aufgenommenen Bewegungen machen kann: Zustände, Ebenen, Hände führen, genau ankommen.
use super::{
    R,
    access::{V3, attempt, table_or},
    character::{edit, figure},
    entity::{Ent, field, info},
    error::{bad, err},
};
use crate::{
    anim::{
        Clip,
        motion::{Muzzle, PoseSource, Report, Warp},
    },
    world::{Char, Entity},
};
use glam::Vec3;
use mlua::{FromLua, Lua, Table, UserDataFields, UserDataMethods, Value};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct OverlayOpts {
    fade: Option<f32>,
    speed: Option<f32>,
    weight: Option<f32>,
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct GripOpts {
    aim: Option<Vec3>,
    line: Option<Vec3>,
    up: Option<Vec3>,
}

const OWN: [&str; 6] = ["to", "yaw", "from", "until", "most", "within"];

/// Zeitpunkt in einer Animation: Sekunden oder der Name eines Ereignisses
fn moment(lua: &Lua, c: &Clip, v: Value) -> R<f32> {
    let Value::String(s) = &v else { return f32::from_lua(v, lua) };
    let s = s.to_str()?;
    match c.events.iter().find(|e| *s == *e.name) {
        Some(e) => Ok(e.t),
        None => bad(format!("'{}' has no event '{}'", c.name, &*s)),
    }
}
/// Optionen von `play`, die den Weg und das Tempo einer Animation auf ein Ziel ausrichten. Gibt die
/// übrigen Optionen zurück und was danach mit der Figur zu tun ist.
pub(super) fn aim(lua: &Lua, clip: &Clip, o: Option<Table>) -> R<(Option<Table>, impl FnOnce(&mut Char) + use<>)> {
    let mut warp = None;
    let mut within = None;
    let mut rest = o.clone();
    if let Some(o) = o {
        let mut own: [Value; 6] = std::array::from_fn(|_| Value::Nil);
        for (v, k) in own.iter_mut().zip(OWN) {
            *v = o.get(k)?;
        }
        if own.iter().any(|v| !v.is_nil()) {
            // Die Tabelle gehört dem Skript, also eine eigene ohne diese Einträge
            let t = lua.create_table()?;
            for p in o.pairs::<Value, Value>() {
                let (k, v) = p?;
                if !k.as_string().is_some_and(|k| OWN.iter().any(|o| k == o)) {
                    t.set(k, v)?;
                }
            }
            rest = Some(t);
        }
        let [to, yaw, from, until, most, secs] = own;
        let until = if until.is_nil() { clip.len } else { moment(lua, clip, until)? };
        let from = if from.is_nil() { 0.0 } else { moment(lua, clip, from)? };
        let num = |v: Value| Option::<f32>::from_lua(v, lua);
        let (yaw, most) = (num(yaw)?, num(most)?.unwrap_or(1.5));
        within = num(secs)?.map(|s| (until, s));
        if !to.is_nil() {
            let to = V3::from_lua(to, lua)?.0;
            warp = Some(Warp { to, yaw: yaw.map(f32::to_radians), from, until, most, paid: Vec3::ZERO });
        } else if yaw.is_some() {
            return bad("play: yaw needs `to`, the place where the character should arrive");
        }
    }
    let then = move |c: &mut Char| {
        c.anim.warp = warp;
        if let Some((t, s)) = within {
            c.anim.arrive(t, s);
        }
    };
    Ok((rest, then))
}

fn report(e: Option<&Entity>) -> Option<Report> {
    Some(e?.char.as_ref()?.anim.motion.as_ref()?.base.as_ref()?.report())
}
/// Etwas an der Grundbewegung ändern, `f` sagt, ob es das gibt
fn steer(lua: &Lua, t: &Ent, what: &str, f: impl FnOnce(&mut dyn PoseSource) -> bool) -> R<()> {
    edit(lua, t, |c| {
        let Some(b) = c.anim.motion.as_mut().and_then(|m| m.base.as_mut()) else {
            return bad("this needs a character with `moves = \"…\"` in characters/");
        };
        if f(b.as_mut()) { Ok(()) } else { bad(format!("the moves file of this character has no {what}")) }
    })
}
pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    // Wohin sie sich gerade dreht. `turn` setzt es, damit aufgenommene Drehungen rechtzeitig beginnen.
    field(
        f,
        "heading",
        |e| Ok(e.char.as_ref().and_then(|c| c.heading)),
        |e, v: Option<f32>| {
            if let Some(c) = e.char.as_mut() {
                c.heading = v;
            }
            Ok(())
        },
    );
    // Wie sehr sie außer Atem ist, 0..1
    field(
        f,
        "effort",
        |e| Ok(e.char.as_ref().map(|c| c.anim.breath.effort)),
        |e, v: Option<f32>| {
            if let Some(c) = e.char.as_mut() {
                c.anim.breath.effort = v.unwrap_or(0.0).clamp(0.0, 1.0);
            }
            Ok(())
        },
    );
    // Zustand aus moves/ und die Aufnahme, die gerade läuft
    info(f, "state", |e| report(e).map(|r| r.state));
    // Wie schnell stehende Füße gerade rutschen, m/s
    info(f, "slide", |e| e.and_then(|e| e.char.as_ref()?.anim.motion.as_ref()).map_or(0.0, |m| m.slide));
    info(f, "motion", |e| report(e).map(|r| r.take).filter(|t| !t.is_empty()));
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("enter", |lua, t, n: String| steer(lua, t, &format!("state '{n}'"), |b| b.enter(&n)));
    m.add_method("param", |lua, t, (n, v): (String, f32)| {
        steer(lua, t, &format!("'{n}' under [param]"), |b| b.set(&n, v))
    });
    m.add_method("overlay", |lua, t, (slot, n, o): (String, Option<String>, Option<Table>)| {
        let o: OverlayOpts = table_or(lua, o)?;
        let fade = o.fade.unwrap_or(0.2);
        attempt(lua, |w| {
            let c = n.map(|n| w.clip(t.0, &n)).transpose().map_err(err)?;
            let Some(e) = w.get_mut(t.0) else { return Ok(()) };
            let who = figure(e)?;
            if !who.anim.rig.human() {
                return bad(
                    "e:overlay needs a human skeleton. Give the animation `upper = true` in anims/ and play it \
                            with e:play, then the legs go on",
                );
            }
            let m = who.anim.motion();
            match c {
                None => m.lift(&slot, fade),
                Some(c) => {
                    m.overlay(&slot, c, fade, o.speed.unwrap_or(1.0), o.weight.unwrap_or(1.0)).map_err(err)?;
                }
            }
            Ok(())
        })
    });
    super::guide::methods(m);
    // Linke Hand an den Vorderschaft der Waffe in der rechten, Ort in deren Achsen, und wohin die Waffe zeigt
    m.add_method("grip", |lua, t, (at, o): (Option<V3>, Option<Table>)| {
        let o: GripOpts = table_or(lua, o)?;
        let aim = o.aim.and_then(Vec3::try_normalize);
        let aim = aim.map(|dir| Muzzle { dir, line: o.line.unwrap_or(Vec3::Z), up: o.up.unwrap_or(Vec3::X) });
        edit(lua, t, |c| {
            c.anim.motion().grip(at.map(|v| v.0), aim);
            Ok(())
        })
    });
}

//! Tiere für Skripte: Gangart, Füße, Reiten. Dazu das Sitzen in Fahrzeugen.
use super::{
    R,
    access::{V3, attempt, with},
    entity::{Ent, handle, info},
    error::{bad, err},
};
use crate::{
    anim::Reins,
    world::{Chair, Wheel},
};
use glam::Vec3;
use mlua::{Table, UserDataFields, UserDataMethods, Value};

/// `nil`: das des Autos, `false`: keines, oder `{ at, tilt, radius, round }`
fn wheel(v: Value) -> R<Wheel> {
    match v {
        Value::Nil | Value::Boolean(true) => Ok(Wheel::Own),
        Value::Boolean(false) => Ok(Wheel::None),
        Value::Table(t) => Ok(Wheel::At {
            at: t.get::<V3>("at")?.0,
            tilt: t.get::<Option<f32>>("tilt")?.unwrap_or(25.0),
            radius: t.get::<Option<f32>>("radius")?.unwrap_or(0.18).clamp(0.05, 2.0),
            round: t.get::<Option<f32>>("round")?.unwrap_or(0.014).clamp(0.003, 0.1),
        }),
        _ => bad("e:sit: wheel is false or a table with at, tilt, radius and round"),
    }
}
pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    // "stand", "walk", "amble", "trot", "canter", "gallop", "air", bei anderen Figuren nil
    info(f, "pace", |e| {
        e.and_then(|e| e.char.as_ref()).filter(|c| c.anim.rig.beast.is_some()).map(|c| c.anim.beast.pace())
    });
    // Kanter und Galopp: Greift das linke Vorderbein zuletzt vor?
    info(f, "lead", |e| {
        let c = e.and_then(|e| e.char.as_ref()).filter(|c| c.anim.rig.beast.is_some());
        c.map(|c| if c.anim.beast.left_lead() { "left" } else { "right" })
    });
    // Was es trägt: Schwimmt es gerade, und kann es das?
    info(f, "swimming", |e| e.and_then(|e| e.char.as_ref()).is_some_and(|c| c.stance.float));
    info(f, "swims", |e| e.and_then(|e| e.char.as_ref().and_then(|c| c.draft(e.scale.x))).is_some());
    info(f, "winged", |e| {
        let beast = e.and_then(|e| e.char.as_ref()).and_then(|c| c.anim.rig.beast.as_ref());
        beast.is_some_and(|p| p.wings.is_some())
    });
    info(f, "stride", |e| e.and_then(|e| e.char.as_ref()).map_or(0.0, |c| c.anim.beast.phase()));
    // Tier, auf dem die Figur sitzt, auch schon beim Aufsteigen
    f.add_field_method_get("mounted", |lua, t| {
        let id = with(lua, |w| w.get(t.0).and_then(|e| e.char.as_ref()).and_then(|c| c.mount).map(|m| m.on))?;
        id.map_or(Ok(Value::Nil), |id| handle(lua, id))
    });
    f.add_field_method_get("rider", |lua, t| with(lua, |w| w.rider(t.0))?.map_or(Ok(Value::Nil), |id| handle(lua, id)));
    // Wo ein Reiter säße, nil ohne Sattel
    info(f, "saddle", |e| {
        let (e, c) = e.and_then(|e| Some((e, e.char.as_ref()?)))?;
        let (bone, d) = c.saddle()?;
        let (q, p) = c.anim.global[bone];
        Some(V3(p + q * (d.at * e.scale.x)))
    });
    // 0 = steht daneben, 1 = sitzt fest im Sattel
    info(f, "seated", |e| e.and_then(|e| e.char.as_ref()).and_then(|c| c.mount).map_or(0.0, |m| m.k));
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("mount", |lua, t, (on, seconds): (mlua::AnyUserData, Option<f32>)| {
        let on = on.borrow::<Ent>()?.0;
        attempt(lua, |w| w.mount(t.0, on, seconds.unwrap_or(1.7)).map_err(err))
    });
    // In ein Ding setzen: { at, yaw, legs = { vor, unter }, out, seconds, wheel = { at, tilt, radius, round } }
    m.add_method("sit", |lua, t, (on, o): (mlua::AnyUserData, Option<Table>)| {
        let on = on.borrow::<Ent>()?.0;
        let o = o.map_or_else(|| lua.create_table(), Ok)?;
        for p in o.pairs::<String, Value>() {
            let k = p?.0;
            if !["at", "yaw", "legs", "out", "seconds", "wheel"].contains(&k.as_str()) {
                return bad(format!("e:sit: unknown key '{k}'. Allowed: at, yaw, legs, out, seconds, wheel"));
            }
        }
        let chair = Chair {
            at: o.get::<Option<V3>>("at")?.map_or(Vec3::Y * 0.45, |v| v.0),
            yaw: o.get::<Option<f32>>("yaw")?.unwrap_or(0.0),
            legs: o.get::<Option<[f32; 2]>>("legs")?.unwrap_or([0.55, 0.30]),
            out: o.get::<Option<V3>>("out")?.map_or(Vec3::NEG_X * 1.4, |v| v.0),
            aim: None,
            wheel: wheel(o.get("wheel")?)?,
        };
        let seconds = o.get::<Option<f32>>("seconds")?.unwrap_or(0.9);
        attempt(lua, |w| w.sit(t.0, on, chair, seconds).map_err(err))
    });
    // Wer sitzt, hält seine Waffe dorthin. nil: Hände ans Lenkrad
    m.add_method("sit_aim", |lua, t, dir: Option<V3>| {
        with(lua, |w| {
            let c = w.get_mut(t.0).and_then(|e| e.char.as_mut());
            if let Some(s) = c.and_then(|c| c.mount.as_mut()).and_then(|m| m.chair.as_mut()) {
                s.aim = dir.and_then(|d| d.0.try_normalize());
            }
        })
    });
    m.add_method("dismount", |lua, t, (seconds, side): (Option<f32>, Option<String>)| {
        let side = match side.as_deref() {
            None | Some("left") => -1.0,
            Some("right") => 1.0,
            Some(s) => return bad(format!("dismount: '{s}' is not a side. Use \"left\" or \"right\".")),
        };
        with(lua, |w| w.dismount(t.0, seconds.unwrap_or(1.3), side))
    });
    // Aus dem Sattel springen oder fliegen, mit dem Schwung des Tiers und dazu `push`
    m.add_method("unseat", |lua, t, push: Option<V3>| with(lua, |w| w.unseat(t.0, push.map_or(Vec3::ZERO, |p| p.0))));
    // Welche Hände an den Zügeln bleiben, während eine Animation den Oberkörper führt
    m.add_method("reins", |lua, t, hands: String| {
        let hands = match &hands[..] {
            "both" => Reins::Both,
            "left" => Reins::Left,
            "none" => Reins::None,
            s => return bad(format!("e:reins: '{s}' is not known. Use \"both\", \"left\" or \"none\".")),
        };
        with(lua, |w| {
            if let Some(m) = w.get_mut(t.0).and_then(|e| e.char.as_mut()).and_then(|c| c.mount.as_mut()) {
                m.reins = hands;
            }
        })
    });
    // Alle Füße: wo die Zehen wirklich sind und ob der Fuß gerade steht. Damit misst man Rutschen und Einsinken.
    m.add_method("feet", |lua, t, ()| {
        let feet = attempt(lua, |w| match w.get(t.0).and_then(|e| e.char.as_ref().map(|c| (c, e.scale.x))) {
            Some((c, s)) => Ok(c.anim.soles(s)),
            None => bad("e:feet needs a character with [beast] in characters/"),
        })?;
        let out = lua.create_table()?;
        for (pos, down) in feet {
            let r = lua.create_table()?;
            (r.set("pos", V3(pos))?, r.set("down", down)?);
            out.push(r)?;
        }
        Ok::<_, mlua::Error>(out)
    });
}

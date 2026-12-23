//! Tiere für Skripte: Gangart, Füße, Reiten.
use super::{
    access::{V3, attempt, with},
    entity::{Ent, handle, info},
    error::{bad, err},
};
use mlua::{UserDataFields, UserDataMethods, Value};

pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    // "stand", "walk", "amble", "trot", "canter", "gallop", "air", bei anderen Figuren nil
    info(f, "pace", |e| {
        e.and_then(|e| e.char.as_ref()).filter(|c| c.anim.rig.beast.is_some()).map(|c| c.anim.beast.pace())
    });
    info(f, "stride", |e| e.and_then(|e| e.char.as_ref()).map_or(0.0, |c| c.anim.beast.phase()));
    // Tier, auf dem die Figur sitzt, auch schon beim Aufsteigen
    f.add_field_method_get("mounted", |lua, t| {
        let id = with(lua, |w| w.get(t.0).and_then(|e| e.char.as_ref()).and_then(|c| c.mount).map(|m| m.on))?;
        id.map_or(Ok(Value::Nil), |id| handle(lua, id))
    });
    f.add_field_method_get("rider", |lua, t| with(lua, |w| w.rider(t.0))?.map_or(Ok(Value::Nil), |id| handle(lua, id)));
    // 0 = steht daneben, 1 = sitzt fest im Sattel
    info(f, "seated", |e| e.and_then(|e| e.char.as_ref()).and_then(|c| c.mount).map_or(0.0, |m| m.k));
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("mount", |lua, t, (on, seconds): (mlua::AnyUserData, Option<f32>)| {
        let on = on.borrow::<Ent>()?.0;
        attempt(lua, |w| w.mount(t.0, on, seconds.unwrap_or(1.7)).map_err(err))
    });
    m.add_method("dismount", |lua, t, (seconds, side): (Option<f32>, Option<String>)| {
        let side = match side.as_deref() {
            None | Some("left") => -1.0,
            Some("right") => 1.0,
            Some(s) => return bad(format!("dismount: '{s}' is not a side. Use \"left\" or \"right\".")),
        };
        with(lua, |w| w.dismount(t.0, seconds.unwrap_or(1.3), side))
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

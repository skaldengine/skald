//! `e:act`: etwas tun, ohne die Animation zu nennen. Die Engine sucht die passende Aufnahme.
use super::{
    R,
    access::{attempt, table_or},
    entity::Ent,
    error::{bad, err},
};
use crate::world::Task;
use glam::Vec3;
use mlua::{Lua, Table, UserDataMethods};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Opts {
    way: Option<Vec3>,
    to: Option<Vec3>,
    yaw: Option<f32>,
    push: Option<Vec3>,
    at: Option<Vec3>,
    rise: Option<f32>,
    until: Option<String>,
    within: Option<f32>,
    most: Option<f32>,
    fade: Option<f32>,
    speed: Option<f32>,
    hold: bool,
}
fn task(lua: &Lua, t: &Ent, o: Option<Table>) -> R<Task> {
    let o: Opts = table_or(lua, o)?;
    if o.way.is_some() && o.to.is_some() {
        return bad("e:act: `way` is the distance and `to` the place, give only one of them");
    }
    if o.within.is_some_and(|s| s <= 0.0) || o.speed.is_some_and(|s| s <= 0.0) {
        return bad("e:act: within and speed must be greater than 0");
    }
    let here = attempt(lua, |w| w.get(t.0).map_or_else(|| bad("the character no longer exists"), |e| Ok(e.pos)))?;
    let way = o.way.or(o.to.map(|to| to - here));
    let Opts { yaw, push, at, rise, until, within, most, fade, speed, hold, .. } = o;
    Ok(Task { way, yaw, push, at, rise, until, within, most, fade, speed, hold })
}

pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    // Gibt die Dauer und den Namen der Animation zurück
    m.add_method("act", |lua, t, (n, o): (String, Option<Table>)| {
        let task = task(lua, t, o)?;
        attempt(lua, |w| w.act(t.0, &n, &task).map(|(clip, secs)| (secs, clip)).map_err(err))
    });
    // Was sie dafür zur Auswahl hätte, das Beste zuerst: zum Nachsehen, warum es diese wurde
    m.add_method("acts", |lua, t, (n, o): (String, Option<Table>)| {
        let task = task(lua, t, o)?;
        let all = attempt(lua, |w| w.acts(t.0, &n, &task).map(|a| a.1).map_err(err))?;
        let out = lua.create_table()?;
        for p in all {
            let r = lua.create_table()?;
            (r.set("clip", p.clip.name.as_str())?, r.set("cost", p.cost)?, r.set("start", p.start)?);
            out.push(r)?;
        }
        Ok(out)
    });
    // Hat sie überhaupt etwas dafür?
    m.add_method("can", |lua, t, n: String| {
        attempt(lua, |w| {
            let c = w.get(t.0).and_then(|e| e.char.as_ref());
            Ok(c.is_some_and(|c| !c.acts.pool(&c.clips, &n).1.is_empty()))
        })
    });
}

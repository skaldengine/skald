//! Was ein Skript einer Figur über Wege und Sinne sagen kann: `e:go_to(…)`, `e:senses{…}`, `e:knows(…)`.
use super::{
    R,
    access::{V3, attempt, table_or, with},
    entity::{Ent, handle},
    error::bad,
    nav::agent,
};
use crate::{
    ai::{Goal, Order, Profile, SenseDesc, Track},
    world::World,
};
use glam::{Vec2, Vec3};
use mlua::{Lua, LuaSerdeExt, Table, UserDataFields, UserDataMethods, Value};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct GoOpts {
    speed: f32,
    near: Option<f32>,
    yaw: Option<f32>,
    turn: f32,
    accel: f32,
    costs: BTreeMap<String, f32>,
    hold: bool,
    agent: Option<String>,
}
impl Default for GoOpts {
    fn default() -> Self {
        let (costs, agent) = Default::default();
        Self { speed: 1.4, near: None, yaw: None, turn: 260.0, accel: 5.0, costs, hold: false, agent }
    }
}
/// `v3`, ein Ding oder `{ leader, right = 1, back = 2 }`
fn goal(lua: &Lua, v: &Value) -> R<Goal> {
    Ok(match v {
        Value::UserData(u) => Goal::Entity(u.borrow::<Ent>()?.0),
        Value::Table(t) => {
            let off =
                Vec2::new(t.get::<Option<f32>>("right")?.unwrap_or(0.0), t.get::<Option<f32>>("back")?.unwrap_or(0.0));
            Goal::Slot(t.get::<Ent>(1)?.0, off)
        }
        Value::Vector(_) => Goal::At(<V3 as mlua::FromLua>::from_lua(v.clone(), lua)?.0),
        _ => return bad("e:go_to needs a place, an entity or { leader, right = 1, back = 2 }"),
    })
}
fn go(lua: &Lua, t: &Ent, (to, o): (Value, Option<Table>)) -> R<()> {
    let goal = goal(lua, &to)?;
    let face = o.as_ref().map(|o| o.raw_get::<Option<Ent>>("face")).transpose()?.flatten().map(|e| e.0);
    let plain = match (&o, face) {
        // `face` ist ein Ding, der Rest sind einfache Werte
        (Some(o), Some(_)) => {
            let c = lua.create_table()?;
            for p in o.clone().pairs::<String, Value>() {
                let (k, v) = p?;
                if k != "face" {
                    c.set(k, v)?;
                }
            }
            Some(c)
        }
        _ => o,
    };
    let o: GoOpts = table_or(lua, plain)?;
    // Beides begrenzt die Drehung in einem Bild
    if o.turn.is_nan() || o.turn < 0.0 || o.yaw.is_some_and(f32::is_nan) {
        return bad("e:go_to: turn is in degrees per second, 0 or more, and yaw in degrees");
    }
    attempt(lua, |w| {
        if w.get(t.0).is_none() {
            return Ok(());
        }
        if w.get(t.0).is_some_and(|e| e.char.is_none()) {
            return bad("e:go_to only works for characters");
        }
        let mut ai = std::mem::take(&mut w.ai);
        let r = (|| {
            let Some(nav) = &ai.nav else {
                return bad("e:go_to needs a navigation mesh. Add a [nav] table to the scene file");
            };
            let net = o.agent.as_deref().map(|a| agent(nav, Some(a))).transpose()?;
            let near = o.near.unwrap_or(if matches!(goal, Goal::Entity(_)) { 1.5 } else { 0.25 });
            let (speed, yaw, turn, accel, costs, hold) = (o.speed, o.yaw, o.turn, o.accel, o.costs, o.hold);
            ai.walk.go(nav, w, t.0, Order { goal, speed, near, yaw, face, turn, accel, costs, hold, net });
            Ok(())
        })();
        w.ai = ai;
        r
    })
}
fn halt(w: &mut World, id: u32) {
    let mut ai = std::mem::take(&mut w.ai);
    ai.walk.halt(w, id);
    w.ai = ai;
}
fn track(lua: &Lua, of: u32, t: &Track, now: f64) -> R<Table> {
    let r = lua.create_table()?;
    (r.set("who", handle(lua, of)?)?, r.set("aware", t.aware)?, r.set("seen", t.seen)?);
    (r.set("pos", V3(t.at))?, r.set("vel", V3(t.vel))?, r.set("since", now - t.time)?);
    (r.set("light", t.light)?, r.set("part", t.part)?, r.set("how", t.how)?);
    r.set("level", ["calm", "suspicious", "spotted"][t.level as usize])?;
    Ok(r)
}

pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    // Wie es mit dem Weg steht, nil = niemand hat sie losgeschickt
    f.add_field_method_get("going", |lua, t| with(lua, |w| w.ai.walk.list.get(&t.0).map(|m| m.phase.name())));
    // Unter diesem Namen findet ein Spielstand sie wieder, nil = er kennt sie nicht
    f.add_field_method_get("key", |lua, t| with(lua, |w| w.key_of(t.0)));
    // Szene oder Zone, in deren Datei sie steht, und wo dort. Auch was ein Skript mit save = true hinstellte
    f.add_field_method_get("_place", |lua, t| with(lua, |w| w.place_of(t.0).map(String::from)));
    f.add_field_method_get("_began", |lua, t| {
        with(lua, |w| {
            let made = || w.get(t.0)?.saved.as_ref().map(|s| s.1.stand());
            w.began(t.0).or_else(made).map(|b| V3(b.0))
        })
    });
    // Meter bis zur nächsten Kamera oder, auf einem Server, bis zur nächsten Figur eines Spielers
    f.add_field_method_get("watched", |lua, t| {
        with(lua, |w| w.get(t.0).map_or(f32::INFINITY, |e| w.onlooker(e.pos).distance(e.pos)))
    });
    // Zu wem sie in den Augen der anderen gehört, "" = niemand achtet auf sie
    f.add_field_method_get("team", |lua, t| with(lua, |w| w.ai.senses.team(t.0).to_string()));
    f.add_field_method_set("team", |lua, t, team: String| with(lua, |w| w.ai.senses.set_team(t.0, team)));
    f.add_field_method_get("lit", |lua, t| {
        with(lua, |w| {
            let Some(p) = w.get(t.0).map(|e| e.pos + Vec3::Y * 1.2) else { return 0.0 };
            let mut ai = std::mem::take(&mut w.ai);
            let l = ai.senses.light(w, p, Some(t.0));
            w.ai = ai;
            l
        })
    });
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("go_to", go);
    m.add_method("halt", |lua, t, ()| with(lua, |w| halt(w, t.0)));
    m.add_method("senses", |lua, t, o: Option<Table>| {
        let d = o.map(|o| lua.from_value::<SenseDesc>(Value::Table(o))).transpose()?;
        with(lua, |w| match d {
            Some(d) => drop(w.ai.senses.list.insert(t.0, d)),
            None => drop(w.ai.senses.list.remove(&t.0)),
        })
    });
    m.add_method("profile", |lua, t, o: Option<Table>| {
        let d: Profile = table_or(lua, o)?;
        with(lua, |w| drop(w.ai.senses.profiles.insert(t.0, d)))
    });
    m.add_method("knows", |lua, t, of: Ent| {
        let (k, now) = with(lua, |w| (w.ai.senses.tracks.get(&(t.0, of.0)).cloned(), w.time))?;
        k.map(|k| track(lua, of.0, &k, now)).transpose()
    });
    // Alle, von denen sie etwas weiß, oder nur die `most` wichtigsten. Die Reihenfolge ist die von `Mind:look_around`
    m.add_method("known", |lua, t, most: Option<usize>| {
        let (mut all, now) = with(lua, |w| {
            let here = w.get(t.0).map_or(Vec3::ZERO, |e| e.pos);
            let rank = |v: &Track| {
                let sure = if v.level == 2 { 2.0 } else { v.aware };
                sure + if v.seen { 0.5 } else { 0.0 } - here.distance(v.at) * 0.02
            };
            let own = w.ai.senses.tracks.range((t.0, 0)..=(t.0, u32::MAX));
            (own.map(|(k, v)| (rank(v), k.1, v.clone())).collect::<Vec<_>>(), w.time)
        })?;
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        all.truncate(most.unwrap_or(usize::MAX));
        all.iter().map(|(_, of, k)| track(lua, *of, k, now)).collect::<R<Vec<_>>>()
    });
    // Einer Figur von einem anderen erzählen. Mit `ago` weiß sie es schon so viele Sekunden, und niemand merkt auf
    m.add_method("tell", |lua, t, (of, at, aware, ago): (Ent, Option<V3>, Option<f32>, Option<f32>)| {
        with(lua, |w| {
            let Some(p) = at.map(|p| p.0).or_else(|| w.get(of.0).map(|e| e.pos)) else { return };
            let now = w.time;
            let aware = aware.unwrap_or(1.0);
            w.ai.senses.learn(t.0, of.0, aware, p, "told", now - f64::from(ago.unwrap_or(0.0)));
            if ago.is_some() {
                w.ai.senses.settle(t.0, of.0);
            }
        })
    });
    m.add_method("forget", |lua, t, of: Option<Ent>| {
        with(lua, |w| match of {
            Some(o) => drop(w.ai.senses.tracks.remove(&(t.0, o.0))),
            None => w.ai.senses.tracks.retain(|k, _| k.0 != t.0),
        })
    });
}

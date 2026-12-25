//! `world:traffic()`: der Verkehr einer Szene mit `[traffic]`. Wege durch das Netz, Spuren, Ampeln und die Autos selbst.
use super::{
    R,
    access::{V3, attempt, with},
    entity::{Ent, handle},
    error::bad,
};
use crate::{cars::Streets, world::World};
use mlua::{Lua, Table, UserData, UserDataFields, UserDataMethods, Value};
use skald_drive::street::Rule;

pub(super) struct TrafficU;

/// nil in einer Szene ohne Verkehr
pub(super) fn traffic(lua: &Lua) -> R<Value> {
    if with(lua, |w| w.garage.as_ref().is_some_and(|g| g.streets.is_some()))? {
        return Ok(Value::UserData(lua.create_userdata(TrafficU)?));
    }
    Ok(Value::Nil)
}
/// Die Szene kann inzwischen eine andere sein
fn on<T>(lua: &Lua, f: impl FnOnce(&mut Streets, &mut World) -> T) -> R<T> {
    attempt(lua, |w| match w.on_streets(f) {
        Some(x) => Ok(x),
        None => bad("this scene has no [traffic]"),
    })
}
fn heading(d: Option<V3>) -> Option<glam::Vec3> {
    d.map(|d| d.0).filter(|d| d.length_squared() > 1e-6)
}
impl UserData for TrafficU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("count", |lua, _| on(lua, |s, _| s.flow.agents.len()));
        f.add_field_method_get("length", |lua, _| on(lua, |s, _| s.flow.net.length));
        f.add_field_method_get("roads", |lua, _| on(lua, |s, _| s.flow.net.roads.clone()));
        f.add_field_method_get("running", |lua, _| on(lua, |s, _| s.runs));
        f.add_field_method_set("running", |lua, _, v: bool| on(lua, |s, _| s.runs = v));
        // Uhr der Ampeln, zum Teilen über das Netz
        f.add_field_method_get("clock", |lua, _| on(lua, |s, _| s.flow.now));
        f.add_field_method_set("clock", |lua, _, v: f32| {
            if !v.is_finite() {
                return bad("traffic.clock wants a number of seconds");
            }
            on(lua, |s, _| s.flow.now = v.max(0.0))
        });
        f.add_field_method_get("cars", |lua, _| {
            let all: Vec<u32> = on(lua, |s, _| s.near().map(|n| n.1).collect())?;
            all.into_iter().map(|id| handle(lua, id)).collect::<R<Vec<Value>>>()
        });
        f.add_field_method_get("junctions", |lua, _| {
            let all = on(lua, |s, _| {
                let one = |n: &skald_drive::street::Node| (n.name.clone(), n.pos, n.radius, word(n.rule));
                s.flow.net.nodes.iter().map(one).collect::<Vec<_>>()
            })?;
            let one = |(name, pos, radius, rule)| -> R<Table> {
                let t = lua.create_table()?;
                (t.set("name", name)?, t.set("pos", V3(pos))?, t.set("radius", radius)?, t.set("rule", rule)?);
                Ok(t)
            };
            all.into_iter().map(one).collect::<R<Vec<Table>>>()
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // Punkte für `car:course`, nil, wenn keine Straße dorthin führt
        m.add_method("route", |lua, _, (from, to, dir): (V3, V3, Option<V3>)| {
            let way = on(lua, |s, _| s.flow.net.route(from.0, to.0, heading(dir)))?;
            Ok(way.map(|w| w.into_iter().map(V3).collect::<Vec<_>>()))
        });
        m.add_method("lane", |lua, _, (p, dir): (V3, Option<V3>)| {
            let Some(l) = on(lua, |s, _| s.lane(p.0, heading(dir)))? else { return Ok(None) };
            let t = lua.create_table()?;
            (t.set("pos", V3(l.pos))?, t.set("dir", V3(l.dir))?, t.set("road", l.road)?);
            (t.set("speed", l.speed)?, t.set("away", l.away)?);
            t.set("yaw", (-l.dir.x).atan2(-l.dir.z).to_degrees())?;
            Ok(Some(t))
        });
        // Farbe und Meter bis dorthin, nil, wo keine Ampel gilt
        m.add_method("light", |lua, _, (p, dir): (V3, Option<V3>)| {
            let l = on(lua, |s, _| s.signal(p.0, heading(dir)))?;
            Ok((l.map(|l| l.0.word()), l.map(|l| l.1)))
        });
        m.add_method("clear", |lua, _, (p, by): (V3, f32)| on(lua, |s, w| s.clear(w, p.0, by.max(0.0))));
        m.add_method("take", |lua, _, e: Ent| on(lua, |s, w| s.give(w, e.0)));
    }
}
fn word(r: Rule) -> &'static str {
    match r {
        Rule::Priority => "priority",
        Rule::Right => "right",
        Rule::Stop => "stop",
        Rule::Lights => "lights",
    }
}

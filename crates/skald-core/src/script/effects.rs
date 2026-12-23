//! `fx`: Teilchen, Quellen, Klingenspuren, Blitze, Ringe und Abdrücke im Schnee.
use super::{R, access::with, entity::Ent, error::bad};
use crate::fx::{BoltDesc, FxDesc, KINDS, RingDesc, TracerDesc, TrailDesc};
use glam::{Vec2, Vec3};
use mlua::{Lua, LuaSerdeExt, Table, UserData, UserDataMethods, Value};
use serde::Deserialize;
use skald_render::Stamp;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StampOpts {
    pos: Vec3,
    #[serde(default)]
    dir: Option<Vec3>,
    len: f32,
    width: f32,
    depth: f32,
    #[serde(default)]
    pack: f32,
}
impl StampOpts {
    fn stamp(&self) -> Stamp {
        let d = self.dir.unwrap_or(Vec3::X);
        Stamp {
            pos: [self.pos.x, self.pos.z],
            dir: Vec2::new(d.x, d.z).normalize_or(Vec2::X).into(),
            len: self.len,
            width: self.width,
            depth: self.depth,
            pack: self.pack,
        }
    }
}

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("fx", FxU)
}
struct FxU;
impl UserData for FxU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        particles(m);
        ribbons(m);
        // Abdruck im Schnee
        m.add_method("stamp", |lua, _, t: Table| {
            let s: StampOpts = lua.from_value(Value::Table(t))?;
            with(lua, |w| w.stamps.push(s.stamp()))
        });
    }
}
fn desc(lua: &Lua, t: Table) -> R<FxDesc> {
    let d: FxDesc = lua.from_value(Value::Table(t))?;
    if !KINDS.contains(&d.kind.as_str()) {
        return bad(format!("Unknown fx kind '{}'. Allowed: {}", d.kind, KINDS.join(", ")));
    }
    Ok(d)
}
fn particles<M: UserDataMethods<FxU>>(m: &mut M) {
    m.add_method("burst", |lua, _, t: Table| {
        let d = desc(lua, t)?;
        with(lua, |w| w.burst(&d, d.count))
    });
    m.add_method("emitter", |lua, _, (t, follow): (Table, Option<Ent>)| {
        let d = desc(lua, t)?;
        with(lua, |w| {
            let id = w.new_id();
            w.fx.emitter(id, d, follow.map(|f| f.0));
            id
        })
    });
    m.add_method("rate", |lua, _, (id, r): (u32, f32)| {
        with(lua, |w| {
            if let Some(e) = w.fx.emitters.iter_mut().find(|e| e.id == id) {
                e.desc.rate = r;
            }
        })
    });
    m.add_method("stop", |lua, _, id: u32| with(lua, |w| w.fx.stop(id)));
}
fn ribbons<M: UserDataMethods<FxU>>(m: &mut M) {
    // Leuchtende Spur hinter einer Klinge
    m.add_method("trail", |lua, _, t: Table| {
        let who: Ent = t.get("who")?;
        t.set("who", Value::Nil)?;
        let d: TrailDesc = lua.from_value(Value::Table(t.clone()))?;
        t.set("who", who)?;
        with(lua, |w| {
            let id = w.new_id();
            w.fx.trail(id, who.0, d);
            id
        })
    });
    // Blitz zwischen zwei Punkten
    m.add_method("bolt", |lua, _, t: Table| {
        let d: BoltDesc = lua.from_value(Value::Table(t))?;
        with(lua, |w| w.fx.bolt(d))
    });
    // Leuchtspur eines Geschosses
    m.add_method("tracer", |lua, _, t: Table| {
        let d: TracerDesc = lua.from_value(Value::Table(t))?;
        with(lua, |w| w.fx.tracer(d))
    });
    // Leuchtender Ring am Boden, from == to: Warnkreis
    m.add_method("ring", |lua, _, t: Table| {
        let d: RingDesc = lua.from_value(Value::Table(t))?;
        with(lua, |w| {
            let deck = w.deck(d.pos);
            w.fx.ring(d, deck)
        })
    });
}

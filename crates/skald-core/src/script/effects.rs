//! `fx`: Teilchen, Quellen, Klingenspuren, Blitze, Ringe und Abdrücke im Schnee.
use super::{
    R,
    access::{V3, attempt, with},
    entity::Ent,
    error::{bad, err},
};
use crate::{
    fx::{BoltDesc, FxDesc, RingDesc, TracerDesc, TrailDesc},
    scene::EffectAt,
};
use glam::{Quat, Vec2, Vec3};
use mlua::{FromLua, Lua, LuaSerdeExt, Table, UserData, UserDataMethods, Value};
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
        super::decals::methods(m);
        // Abdruck im Schnee
        m.add_method("stamp", |lua, _, t: Table| {
            let s: StampOpts = lua.from_value(Value::Table(t))?;
            with(lua, |w| w.stamp(s.stamp()))
        });
    }
}
/// Nummer aus `fx:play` und `fx:emitter`, oder ein Ding, dem Effekte folgen
fn number(v: &Value, lua: &Lua) -> R<u32> {
    match v {
        Value::UserData(_) => Ent::from_lua(v.clone(), lua).map(|e| e.0),
        _ => u32::from_lua(v.clone(), lua),
    }
}
fn particles<M: UserDataMethods<FxU>>(m: &mut M) {
    m.add_method("burst", |lua, _, t: Table| {
        let d: FxDesc = lua.from_value(Value::Table(t))?;
        attempt(lua, |w| w.burst(&d, d.count).map_err(err))
    });
    m.add_method("emitter", |lua, _, (t, follow): (Table, Option<Ent>)| {
        let d: FxDesc = lua.from_value(Value::Table(t))?;
        attempt(lua, |w| {
            let id = w.new_id();
            w.fx.emitter(&w.effects, id, &d, follow.map(|f| f.0)).map_err(err)?;
            Ok(id)
        })
    });
    // Effekt aus effects/ oder aus der Bibliothek
    m.add_method("play", |lua, _, (name, t): (String, Option<Table>)| {
        let mut d = EffectAt::default();
        let (mut follow, mut on, mut vel) = (None, None, Vec3::ZERO);
        if let Some(t) = t {
            follow = t.get::<Option<Ent>>("follow")?;
            on = Some(t.get::<Value>("on")?).filter(|v| !v.is_nil());
            vel = t.get::<Option<V3>>("vel")?.map_or(vel, |v| v.0);
            let up = t.get::<Option<V3>>("normal")?;
            let rest = lua.create_table()?;
            for p in t.pairs::<Value, Value>() {
                let (k, v) = p?;
                let own = |k: &[u8]| [&b"follow"[..], b"on", b"vel", b"normal"].contains(&k);
                if k.as_string().is_none_or(|k| !own(&k.as_bytes())) {
                    rest.set(k, v)?;
                }
            }
            d = lua.from_value(Value::Table(rest))?;
            if let Some(n) = up {
                let q = Quat::from_rotation_arc(Vec3::Y, n.0.normalize_or(Vec3::Y));
                let (y, x, z) = q.to_euler(glam::EulerRot::YXZ);
                d.rot = [y, x, z].map(f32::to_degrees);
            }
        }
        d.name = name;
        // Ein Ding, der Name einer Oberfläche, oder `true` für das Gelände
        let (thing, word) = match &on {
            Some(Value::UserData(_)) => (Some(number(on.as_ref().unwrap(), lua)?), None),
            Some(Value::Boolean(true)) => (Some(0), None),
            Some(v) => (None, Some(String::from_lua(v.clone(), lua)?)),
            None => (None, None),
        };
        attempt(lua, |w| {
            // Mit `follow` zählt `pos` von dem Ding aus
            let at = follow.and_then(|f| w.get(f.0)).map_or(Vec3::ZERO, |e| e.pos) + d.pos;
            let on = thing.map(|e| w.matter(e, at)).or(word);
            w.play_on(&d, follow.map(|f| f.0), on.as_deref(), vel).map_err(err)
        })
    });
    m.add_method("rate", |lua, _, (id, r): (Value, f32)| {
        let id = number(&id, lua)?;
        with(lua, |w| w.effect_rate(id, r))
    });
    // Mal der Farbe aller Quellen, für Zauber und für Feuer, das umschlägt
    m.add_method("color", |lua, _, (id, c): (Value, Value)| {
        let (id, c) = (number(&id, lua)?, lua.from_value(c)?);
        with(lua, |w| w.effect_color(id, c))
    });
    // Werte für Shader des Spiels an seinen Teilchen oder an einer Spur
    m.add_method("shade", |lua, _, (id, v): (Value, Value)| {
        let id = number(&id, lua)?;
        let Some(new) = super::shade::values(lua, "fx:shade", Some(v))? else {
            return bad("fx:shade: expected a table of values, like { heat = 1 }");
        };
        attempt(lua, |w| w.effect_shade(id, &new).map_err(|e| err(e.context("fx:shade"))))
    });
    m.add_method("move", |lua, _, (id, p): (u32, V3)| {
        with(lua, |w| w.fx.sources.iter_mut().filter(|s| s.id == id).for_each(|s| (s.pos, s.offset) = (p.0, p.0)))
    });
    // Geschätzt: Was die Karte früher sterben lässt, zählt bis zum Ende seines Lebens
    m.add_method("count", |lua, _, ()| with(lua, |w| w.fx.count()));
    m.add_method("stop", |lua, _, id: Value| {
        let id = number(&id, lua)?;
        with(lua, |w| w.stop_effect(id))
    });
}
fn ribbons<M: UserDataMethods<FxU>>(m: &mut M) {
    // Leuchtende Spur hinter einer Klinge
    m.add_method("trail", |lua, _, t: Table| {
        let thing: Value = t.get("who")?;
        let who = Ent::from_lua(thing.clone(), lua)?;
        t.set("who", Value::Nil)?;
        let d = lua.from_value(Value::Table(t.clone()));
        t.set("who", thing)?;
        let d: TrailDesc = d?;
        attempt(lua, |w| {
            w.check_ribbon(&d.shader, &d.values).map_err(|e| err(e.context("fx:trail")))?;
            let id = w.new_id();
            w.fx.trail(id, who.0, d);
            Ok(id)
        })
    });
    // Blitz zwischen zwei Punkten
    m.add_method("bolt", |lua, _, t: Table| {
        let d: BoltDesc = lua.from_value(Value::Table(t))?;
        attempt(lua, |w| {
            w.check_ribbon(&d.shader, &d.values).map_err(|e| err(e.context("fx:bolt")))?;
            w.fx.bolt(d);
            Ok(())
        })
    });
    // Leuchtspur eines Geschosses
    m.add_method("tracer", |lua, _, t: Table| {
        let d: TracerDesc = lua.from_value(Value::Table(t))?;
        attempt(lua, |w| {
            w.check_ribbon(&d.shader, &d.values).map_err(|e| err(e.context("fx:tracer")))?;
            w.fx.tracer(d);
            Ok(())
        })
    });
    // Leuchtender Ring am Boden, from == to: Warnkreis
    m.add_method("ring", |lua, _, t: Table| {
        let d: RingDesc = lua.from_value(Value::Table(t))?;
        attempt(lua, |w| {
            w.check_ribbon(&d.shader, &d.values).map_err(|e| err(e.context("fx:ring")))?;
            let deck = w.deck(d.pos);
            w.fx.ring(d, deck);
            Ok(())
        })
    });
}

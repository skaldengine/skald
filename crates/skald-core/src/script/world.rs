//! `world`: Dinge finden und erzeugen, Boden und Wasser, Sehstrahlen, Szenenwechsel.
use super::{
    R,
    access::{V3, attempt, with},
    entity::handle,
    env::Moody,
    error::{bad, err},
    parts, physics, traverse,
};
use crate::{
    assets::Height,
    scene::{EntityDesc, PrefabDesc},
    world::{Goto, Seam, World},
};
use glam::Vec3;
use mlua::{BorrowedStr, Lua, LuaSerdeExt, Table, UserData, UserDataFields, UserDataMethods, Value};
use serde::Deserialize;

pub(super) fn register(lua: &Lua) -> R<()> {
    Moody::keep(lua)?;
    lua.globals().set("world", WorldU)
}
pub(super) struct WorldU;
/// Zweite Angabe von `world:load`
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LoadOpts {
    shift: Vec3,
    #[serde(default)]
    carry: Vec<String>,
    #[serde(default = "nothing")]
    data: serde_json::Value,
}
fn nothing() -> serde_json::Value {
    serde_json::json!({})
}
impl UserData for WorldU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("env", |lua, _| Moody::get(lua, |m| &m.env));
        f.add_field_method_get("weather", |lua, _| Moody::get(lua, |m| &m.weather));
        f.add_field_method_get("sky", |lua, _| Moody::get(lua, |m| &m.sky));
        f.add_field_method_get("arrival", |lua, _| {
            with(lua, |w| w.arrival.as_ref().map_or(Ok(Value::Nil), |v| lua.to_value(v)))?
        });
        // Aus einem Spielstand geladen: start() soll nicht von vorn erzählen
        f.add_field_method_get("restored", |lua, _| with(lua, |w| w.memory.restored.is_some()));
        f.add_field_method_get("scene", |lua, _| with(lua, |w| w.scene_name.clone()));
        f.add_field_method_get("version", |lua, _| with(lua, |w| w.game_version.clone()));
        // Falsch auf dem Rechner eines Gasts: Was hier geschieht, bestimmt der Server
        f.add_field_method_get("decides", |lua, _| with(lua, |w| !w.panes.follows));
        f.add_field_method_get("mood_name", |lua, _| with(lua, |w| w.mood().to_string()));
        f.add_field_method_get("fire_power", |lua, _| with(lua, |w| w.scene.fire.as_ref().map_or(0.0, |f| f.power)));
        f.add_field_method_set("fire_power", |lua, _, v: f32| {
            with(lua, |w| {
                if let Some(f) = &mut w.scene.fire {
                    f.power = v;
                }
            })
        });
        f.add_field_method_get("fire_lean", |lua, _| {
            with(lua, |w| w.scene.fire.as_ref().map_or(V3(Vec3::ZERO), |f| V3(Vec3::new(f.lean[0], 0.0, f.lean[1]))))
        });
        f.add_field_method_set("fire_lean", |lua, _, v: V3| {
            with(lua, |w| {
                if let Some(f) = &mut w.scene.fire {
                    f.lean = [v.0.x, v.0.z];
                }
            })
        });
        // 0 = schwarz, 1 = normal
        f.add_field_method_get("show_physics", |lua, _| with(lua, |w| w.yard.sketch));
        f.add_field_method_set("show_physics", |lua, _, v: bool| with(lua, |w| w.yard.sketch = v));
        f.add_field_method_get("fade", |lua, _| with(lua, |w| w.fade));
        f.add_field_method_set("fade", |lua, _, v: f32| with(lua, |w| w.fade = v.clamp(0.0, 1.0)));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        things(m);
        super::guide::pairs(m);
        places(m);
        super::shade::world(m);
        physics::world(m);
        super::fire::world(m);
        // Stimmung aus moods/, überblenden in Sekunden. Ohne Namen zurück zu der der Szene
        m.add_method("mood", |lua, _, (n, secs): (Option<String>, Option<f32>)| {
            attempt(lua, |w| w.set_mood(n.as_deref().unwrap_or(""), secs.unwrap_or(0.0)).map_err(err))
        });
        m.add_method("env_here", |lua, _, k: BorrowedStr| super::env::here(lua, &k));
        // Für `skald set`: gilt auch dort, wo eine Stimmung denselben Wert nennt
        m.add_method("env_pin", |lua, _, (path, v): (String, Value)| {
            let v = lua.from_value(v)?;
            attempt(lua, |w| w.pin_env(&path, v).map_err(err))
        });
        m.add_method("prepare", |lua, _, s: String| with(lua, |w| w.prepare = Some(s)));
        m.add_method("load", |lua, _, (scene, o): (String, Option<Table>)| {
            let seam = o.map(|t| lua.from_value::<LoadOpts>(Value::Table(t))).transpose()?;
            if let Some(o) = &seam
                && [o.shift.x, o.shift.z].iter().any(|a| (a * 4.0).fract() != 0.0)
            {
                return bad("world:load: shift must be a multiple of 0.25 m in x and z");
            }
            let seam = seam.map(|o| Seam { shift: o.shift, carry: o.carry, data: o.data });
            with(lua, |w| w.goto = Some(Goto { scene, seam, store: None }))
        });
        // Ist diese Zone gerade da?
        m.add_method("zone", |lua, _, n: String| {
            let z = with(lua, |w| w.zones.iter().find(|z| z.desc.scene == n).map(|z| z.is_here()))?;
            z.map_or_else(|| bad(format!("world:zone: this scene has no zone '{n}'")), Ok)
        });
        m.add_method("quit", |lua, _, ()| with(lua, |w| w.quit = true));
        m.add_method("random", |lua, _, (a, b): (f32, f32)| with(lua, |w| w.rng.range(a, b)));
    }
}
/// Dinge finden und erzeugen
fn things<M: UserDataMethods<WorldU>>(m: &mut M) {
    m.add_method("find", |lua, _, n: BorrowedStr| {
        with(lua, |w| w.find(&n))?.map_or(Ok(Value::Nil), |i| handle(lua, i))
    });
    m.add_method("all", |lua, _, tag: Option<String>| {
        let ids: Vec<u32> = with(lua, |w| {
            let Some(t) = &tag else { return w.entities.iter().map(|e| e.id).collect() };
            w.entities.asked();
            let tagged = w.entities.called(t).filter(|e| e.tags.contains(t) || e.model == *t);
            tagged.map(|e| e.id).collect()
        })?;
        ids.into_iter().map(|i| handle(lua, i)).collect::<R<Vec<_>>>()
    });
    // Streugut ohne Kollision ist kein Ding, zählen lässt es sich trotzdem
    m.add_method("copies", |lua, _, (model, at, radius): (Option<String>, Option<V3>, Option<f32>)| {
        with(lua, |w| w.copies(model.as_deref(), at.map(|v| v.0), radius.unwrap_or(f32::MAX)))
    });
    // Alles in der Nähe, das Nächste zuerst: mit diesem Tag, Modell oder Namen, ohne Angabe was sich bewegen kann
    m.add_method("near", |lua, _, (at, far, what): (V3, f32, Option<String>)| {
        let ids = with(lua, |w| {
            if what.is_some() {
                w.entities.asked();
            }
            w.near(at.0, far, what.as_deref())
        })?;
        ids.into_iter().map(|i| handle(lua, i)).collect::<R<Vec<_>>>()
    });
    m.add_method("spawn", |lua, _, t: Table| {
        if t.contains_key("prefab")? {
            let d: PrefabDesc = lua.from_value(Value::Table(t))?;
            let id = attempt(lua, |w| w.spawn_prefab(&d).map_err(err))?;
            parts::wire(lua, None)?;
            return handle(lua, id);
        }
        let (t, own) = parts::split(lua, t)?;
        let mut d: EntityDesc = lua.from_value(Value::Table(t))?;
        d.parts = parts::plain(lua, own.as_ref())?;
        let id = attempt(lua, |w| w.spawn(&d).map_err(err))?;
        parts::wire(lua, own.map(|p| (id, p)))?;
        handle(lua, id)
    });
}
/// Boden, Wasser, Sehstrahlen
fn places<M: UserDataMethods<WorldU>>(m: &mut M) {
    // Ohne Höhe das Gelände, mit Höhe auch feste Körper in dieser Höhe oder darunter
    m.add_method("ground", |lua, _, (x, z, y): (f32, f32, Option<f32>)| {
        with(lua, |w| y.map_or_else(|| w.ground(x, z), |y| w.below(x, z, y).y))
    });
    super::water::places(m);
    super::shoot::methods(m);
    m.add_method("track", |lua, _, ()| super::car::track(lua));
    // Nässe auf der Ideallinie und daneben
    m.add_method("track_wet", |lua, _, ()| {
        with(lua, |w| {
            let line = w.garage.as_ref().and_then(|g| g.damp.as_ref()).map_or(0.0, |d| d.line);
            (w.weather.wet * (1.0 - line), w.weather.wet)
        })
    });
    m.add_method("rate_car", |lua, _, (name, parts): (String, Option<Table>)| super::car::rate(lua, &name, parts));
    m.add_method("traffic", |lua, _, ()| super::traffic::traffic(lua));
    m.add_method("track_at", |lua, _, (s, t): (f32, Option<f32>)| super::car::track_at(lua, s, t.unwrap_or(0.0)));
    super::car::tape(m);
    super::land::places(m);
    super::land::fell(m);
    super::dig::soil(m);
    m.add_method("ledge", |lua, _, a: (V3, V3, Option<Table>)| traverse::ledge(lua, a));
    m.add_method("ripple", |lua, _, (at, size, power): (V3, Option<f32>, Option<f32>)| {
        with(lua, |w| w.drops.push([at.0.x, at.0.z, size.unwrap_or(0.3), -0.05 * power.unwrap_or(1.0)]))
    });
    m.add_method("ray", |lua, _, (from, dir, max, o): (V3, V3, f32, Option<Value>)| {
        let table = match o {
            // Kurz für { ignore = ding }
            Some(Value::UserData(u)) => Some(lua.create_table_from([("ignore", u)])?),
            Some(Value::Table(t)) => Some(t),
            None | Some(Value::Nil) => None,
            _ => return bad("world:ray: the fourth value is an entity to ignore or a table of options"),
        };
        let (sight, soil) = physics::sight(table)?;
        if with(lua, |w| w.is_flat())? {
            return super::flat_map::ray(lua, from, dir, max, sight.ignore);
        }
        let cast = |w: &mut World| {
            // Ohne Höhenkarte ist der Boden eben
            let ground = w.height.as_deref().unwrap_or(Height::flat());
            w.phys.look(from.0, dir.0, max, Some(ground).filter(|_| soil), &sight)
        };
        let h = with(lua, cast)?;
        h.map(|h| physics::hit_table(lua, h)).transpose()
    });
}

//! Wasser im Skript: Stand und Strömung an einem Ort, Gezeiten und Zuläufe, Boote steuern.
use super::{
    R,
    access::{V3, attempt, with},
    entity::Ent,
    error::{bad, err},
    shade::values,
    world::WorldU,
};
use crate::{basin::Pool, world::World};
use glam::Vec3;
use mlua::{Lua, LuaSerdeExt, UserData, UserDataFields, UserDataMethods, Value};

/// Ein Gewässer der Szene, gefunden über seinen Namen
pub(super) struct PoolU(String);

pub(super) fn places<M: UserDataMethods<WorldU>>(m: &mut M) {
    // Mit Höhe das Wasser, das dort zählt, wenn mehrere übereinander liegen
    m.add_method("water", |lua, _, (x, z, y): (f32, f32, Option<f32>)| {
        let found = with(lua, |w| {
            let p = Vec3::new(x, y.unwrap_or_else(|| w.ground(x, z)), z);
            w.wet(p).map(|s| (s, w.water_name(p).unwrap_or_default().to_string()))
        })?;
        let Some((s, name)) = found else { return Ok(None) };
        let t = lua.create_table()?;
        (t.set("y", s.y)?, t.set("depth", s.depth.max(0.0))?, t.set("flow", V3(s.flow))?);
        (t.set("normal", V3(s.normal))?, t.set("name", name)?);
        Ok(Some(t))
    });
    m.add_method("pool", |lua, _, n: String| {
        attempt(lua, |w| pool(w, &n).map(|_| ()))?;
        Ok(PoolU(n))
    });
}
fn pool<'a>(w: &'a mut World, n: &str) -> R<&'a mut Pool> {
    let names = w.pools.names().join(", ");
    match w.pools.find(n) {
        Some(p) => Ok(p),
        None => bad(format!("there is no [[water]] called '{n}' here. Available: {names}")),
    }
}
fn change<T>(lua: &Lua, p: &PoolU, f: impl FnOnce(&mut Pool) -> R<T>) -> R<T> {
    attempt(lua, |w| pool(w, &p.0).and_then(f))
}

impl UserData for PoolU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("name", |_, p| Ok(p.0.clone()));
        f.add_field_method_get("level", |lua, p| change(lua, p, |p| Ok(p.level())));
        // Höhe der Wellen eines offenen Meeres, Mittel der höheren
        f.add_field_method_get("sea_height", |lua, p| with(lua, |w| w.pools.sea_height(&p.0)));
        // Kubikmeter in einem gerechneten Wasser
        f.add_field_method_get("volume", |lua, p| with(lua, |w| w.pools.basin(&p.0).map(|b| b.g.volume())));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // Spiegel in so vielen Sekunden auf diese Höhe bringen
        m.add_method("tide", |lua, p, (y, seconds): (f32, Option<f32>)| {
            if !y.is_finite() {
                return bad("pool:tide: the height is not a number");
            }
            change(lua, p, |p| {
                p.tide(y, seconds.unwrap_or(0.0));
                Ok(())
            })
        });
        // Dünung verstärken oder beruhigen: 1 = wie in der Szene
        m.add_method("swell", |lua, p, (k, seconds): (f32, Option<f32>)| {
            if !k.is_finite() {
                return bad("pool:swell: the strength is not a number");
            }
            change(lua, p, |p| if p.rouse(k, seconds.unwrap_or(0.0)) { Ok(()) } else { bad("this water has no swell") })
        });
        // Offenes Meer: In so vielen Sekunden weht es so. Ohne Wind wieder wie in der Szene
        m.add_method("sea", |lua, p, (wind, seconds, dir): (Option<f32>, Option<f32>, Option<f32>)| {
            attempt(lua, |w| {
                pool(w, &p.0)?;
                let ok = w.pools.storm(&p.0, wind, dir, seconds.unwrap_or(0.0));
                if ok { Ok(()) } else { bad(format!("the water '{}' has no sea = {{ … }} in the scene", p.0)) }
            })
        });
        // Werte für seinen Shader. Ohne Tabelle: was Skripte gesetzt haben
        m.add_method("shade", |lua, p, v: Option<Value>| {
            if let Some(s) = values(lua, "pool:shade", v)? {
                attempt(lua, |w| w.shade_water(&p.0, s).map_err(|e| err(e.context("pool:shade"))))?;
            }
            let now = with(lua, |w| w.shades.waters.get(&p.0).cloned())?;
            now.map_or(Ok(Value::Nil), |s| lua.to_value(&s))
        });
        // Zulauf oder Abfluss, Kubikmeter je Sekunde
        m.add_method("spring", |lua, p, (n, rate): (String, f32)| {
            attempt(lua, |w| {
                let known = pool(w, &p.0)?.is_computed();
                let Some(b) = w.pools.basin(&p.0) else {
                    let name = &p.0;
                    return bad(if known {
                        format!("the water '{name}' is only computed around the camera, and that is too far away")
                    } else {
                        format!("the water '{name}' has no springs, because it has no sim = {{ … }}")
                    });
                };
                let mut hit = false;
                for s in b.springs.iter_mut().filter(|s| s.name == n) {
                    (s.rate, hit) = (rate, true);
                }
                if hit { Ok(()) } else { bad(format!("this water has no spring called '{n}'")) }
            })
        });
    }
}

/// Boote: `e:sail(1, 0.3)`, `e:moor(v3(…), 1.5)`
pub(super) fn boat<M: UserDataMethods<Ent>>(m: &mut M) {
    const NONE: &str = "this entity has no boat = { … } in the scene";
    m.add_method("sail", |lua, t, (power, rudder): (f32, Option<f32>)| {
        attempt(lua, |w| {
            let Some(h) = w.phys.helm(t.0) else { return bad(NONE) };
            (h.power, h.rudder) = (power, rudder.unwrap_or(0.0));
            Ok(())
        })
    });
    m.add_method("moor", |lua, t, (at, slack): (Option<V3>, Option<f32>)| {
        attempt(lua, |w| {
            let Some(h) = w.phys.helm(t.0) else { return bad(NONE) };
            h.moor = at.map(|p| (p.0, slack.unwrap_or(0.5)));
            Ok(())
        })
    });
}

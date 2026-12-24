//! `e:shade{ melt = 0.4 }` und `world:shade("ice", { melt = 0.4 })`: Werte für Shader des Spiels, siehe docs/en/shaders.md.
use super::{
    R,
    access::{attempt, with},
    entity::Ent,
    error::{bad, err},
    world::WorldU,
};
use mlua::{FromLua, Lua, LuaSerdeExt, UserDataMethods, Value};
use skald_render::Shade;

pub(super) fn thing<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("shade", |lua, t, v: Option<Value>| {
        if let Some(s) = values(lua, "e:shade", v)? {
            attempt(lua, |w| w.shade(t.0, s).map_err(|e| err(e.context("e:shade"))))?;
        }
        let now = with(lua, |w| w.get(t.0).and_then(|e| e.shade.clone()))?;
        now.map_or(Ok(Value::Nil), |s| lua.to_value(&*s))
    });
}
pub(super) fn world<M: UserDataMethods<WorldU>>(m: &mut M) {
    compute(m);
    screen(m);
    m.add_method("shade", |lua, _, (name, v): (String, Option<Value>)| {
        if let Some(s) = values(lua, "world:shade", v)? {
            attempt(lua, |w| w.shade_material(&name, s).map_err(|e| err(e.context("world:shade"))))?;
        }
        let now = with(lua, |w| w.shades.all.get(&name).cloned())?;
        now.map_or(Ok(Value::Nil), |s| lua.to_value(&s))
    });
}
/// `world:compute("ripples", { at = v3(1, 0, 2) })`: Werte für einen Schritt mit eigenem Speicher
fn compute<M: UserDataMethods<WorldU>>(m: &mut M) {
    // `world:cell("life", 10, 20)`: vier Zahlen, oder viermal nil, solange die Karte noch nicht geantwortet hat
    m.add_method("cell", |lua, _, (name, x, y, z): (String, f64, Option<f64>, Option<f64>)| {
        let at = [x, y.unwrap_or(0.0), z.unwrap_or(0.0)];
        let v = attempt(lua, |w| w.cell(&name, at).map_err(|e| err(e.context("world:cell"))))?;
        let n = |k: usize| v.map(|v| v[k]);
        Ok((n(0), n(1), n(2), n(3)))
    });
    m.add_method("compute", |lua, _, (name, v): (String, Option<Value>)| {
        if let Some(s) = values(lua, "world:compute", v)? {
            attempt(lua, |w| w.set_compute(&name, s).map_err(|e| err(e.context("world:compute"))))?;
        }
        let now = attempt(lua, |w| w.compute_values(&name).cloned().map_err(|e| err(e.context("world:compute"))))?;
        lua.to_value(&now)
    });
}
/// `world:screen("hurt", 0.8, 0.2)`: in 0.2 Sekunden auf diese Stärke. `world:screen("hurt", { color = … })`: Werte
fn screen<M: UserDataMethods<WorldU>>(m: &mut M) {
    let at = |e: anyhow::Error| err(e.context("world:screen"));
    m.add_method("screen", move |lua, _, (name, v, secs): (String, Option<Value>, Option<f32>)| {
        match v {
            Some(Value::Number(_) | Value::Integer(_)) => {
                let to = f32::from_lua(v.unwrap_or(Value::Nil), lua)?;
                attempt(lua, |w| w.fade_screen(&name, to, secs.unwrap_or(0.0)).map_err(at))?;
            }
            v => {
                if let Some(s) = values(lua, "world:screen", v)? {
                    attempt(lua, |w| w.set_screen(&name, s).map_err(at))?;
                }
            }
        }
        attempt(lua, |w| w.screen_strength(&name).map_err(at))
    });
}
/// `None`: Es war nur eine Frage
pub(super) fn values(lua: &Lua, who: &str, v: Option<Value>) -> R<Option<Shade>> {
    let v = match v {
        None | Some(Value::Nil) => return Ok(None),
        Some(v @ Value::Table(_)) => lua.from_value::<serde_json::Value>(v)?,
        Some(v) => return bad(format!("{who}: expected a table of values, got {}", v.type_name())),
    };
    if v.as_array().is_some_and(|a| a.is_empty()) {
        return Ok(Some(Shade::new()));
    }
    serde_json::from_value(v).map(Some).or_else(|_| {
        bad(format!(
            "{who}: each value has to be a number, true or false, a list of numbers or the name of a texture set"
        ))
    })
}

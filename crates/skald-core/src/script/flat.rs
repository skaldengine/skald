//! 2D: `canvas` mit Kamera, Licht und Ebenen, dazu `v2(x, y)`.
use super::{
    R,
    access::{V3, attempt, with},
    camera::view_number,
    entity::Ent,
    error::{bad, err},
};
use crate::{
    flat::{Eye2, Plane, Shock},
    world::{World, merge},
};
use glam::Vec3;
use mlua::{Lua, LuaSerdeExt, UserData, UserDataFields, UserDataMethods, Value};
use serde::{Serialize, de::DeserializeOwned};
use skald_scene::flat2d::LayerDesc;

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("v2", lua.create_function(|_, (x, y): (f32, f32)| Ok(V3(Vec3::new(x, y, 0.0))))?)?;
    lua.globals().set("canvas", CanvasU(0))
}
pub(super) fn plane(w: &mut World) -> R<&mut Plane> {
    match w.flat.as_deref_mut() {
        Some(p) => Ok(p),
        None => bad("canvas only exists in 2D scenes, those with a [canvas] table"),
    }
}
/// Nur ändern, was in der Tabelle steht
pub(super) fn change<T: Serialize + DeserializeOwned>(lua: &Lua, old: &T, v: Value, what: &str) -> R<T> {
    let mut j = serde_json::to_value(old).map_err(mlua::Error::external)?;
    merge(&mut j, lua.from_value(v)?);
    serde_json::from_value(j).map_err(|e| mlua::Error::runtime(format!("{what}: {e}")))
}

/// Leinwand, gesehen durch die Kamera eines Bildes, ab 0. Alles außer der Kamera gilt für alle Bilder
pub(super) struct CanvasU(usize);
/// Kamera lesen
fn eye<T>(w: &mut World, k: usize, f: impl FnOnce(&Eye2) -> T) -> R<T> {
    plane(w)?;
    view_number(w, Some(k + 1))?;
    match plane(w)?.eye_of(k) {
        Some(e) => Ok(f(e)),
        None => bad(format!("canvas: there is no camera {}, see cam:split", k + 1)),
    }
}
/// Kamera ändern
fn turn(lua: &Lua, k: usize, f: impl FnOnce(&mut Eye2)) -> R<()> {
    attempt(lua, |w| {
        let mut e = eye(w, k, Eye2::clone)?;
        f(&mut e);
        w.show_eye(k, e);
        Ok(())
    })
}
/// Wem eine Kamera folgen soll: Dinge oder der Name von einem
fn whom(v: &Value) -> R<(Vec<u32>, String)> {
    Ok(match v {
        Value::Nil => (vec![], String::new()),
        Value::UserData(u) => (vec![u.borrow::<Ent>()?.0], String::new()),
        Value::Table(t) => {
            let all: R<Vec<Ent>> = t.sequence_values().collect();
            (all?.iter().map(|e| e.0).collect(), String::new())
        }
        Value::String(s) => (vec![], s.to_str()?.to_string()),
        v => return bad(format!("canvas.follow: expected an entity, a list or a name, got {}", v.type_name())),
    })
}
impl UserData for CanvasU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        // Ist die Szene flach? Alles andere hier ist sonst ein Fehler
        f.add_field_method_get("active", |lua, _| with(lua, |w| w.is_flat()));
        f.add_field_method_get("at", |lua, c| attempt(lua, |w| eye(w, c.0, |e| V3(e.at.extend(0.0)))));
        f.add_field_method_set("at", |lua, c, v: V3| turn(lua, c.0, |e| e.at = v.0.truncate()));
        f.add_field_method_get("zoom", |lua, c| attempt(lua, |w| eye(w, c.0, |e| e.zoom)));
        f.add_field_method_set("zoom", |lua, c, v: f32| {
            if v.is_nan() {
                return bad("canvas.zoom: this is not a number, something was divided by zero");
            }
            turn(lua, c.0, |e| e.zoom = v.clamp(0.05, 20.0))
        });
        f.add_field_method_get("gravity", |lua, _| attempt(lua, |w| Ok(plane(w)?.desc.canvas.gravity)));
        // Wem die Kamera folgt: Ding, mehrere, Name oder nil
        f.add_field_method_set("follow", |lua, c, v: Value| {
            let (mut who, name) = whom(&v)?;
            attempt(lua, |w| {
                if c.0 > 0 && !name.is_empty() {
                    // Der Name in [canvas.follow] gehört dem ersten Bild
                    let Some(id) = w.find(&name) else {
                        return bad(format!("canvas.follow: there is nothing called '{name}'"));
                    };
                    who.push(id);
                }
                let (some, mut e) = (!who.is_empty() || !name.is_empty(), eye(w, c.0, Eye2::clone)?);
                e.who = who;
                w.show_eye(c.0, e);
                let d = &mut plane(w)?.desc.canvas.follow;
                if some {
                    let d = d.get_or_insert_with(Default::default);
                    if c.0 == 0 {
                        d.who = name;
                    }
                } else if c.0 == 0 {
                    d.iter_mut().for_each(|d| d.who.clear());
                }
                Ok(())
            })
        });
        f.add_field_method_get("look", |lua, _| lua.to_value(&attempt(lua, |w| Ok(plane(w)?.desc.canvas.look))?));
        f.add_field_method_set("look", |lua, _, v: Value| {
            let old = attempt(lua, |w| Ok(plane(w)?.desc.canvas.look))?;
            let new = change(lua, &old, v, "canvas.look")?;
            attempt(lua, |w| {
                plane(w)?.desc.canvas.look = new;
                Ok(())
            })
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // Alles aus [canvas] der Szene: canvas:set{ ambient = {…}, haze = {…} }
        m.add_method("set", |lua, _, v: Value| {
            let old = attempt(lua, |w| Ok(plane(w)?.desc.canvas.clone()))?;
            let new = change(lua, &old, v, "canvas:set")?;
            new.check().map_err(err)?;
            attempt(lua, |w| {
                plane(w)?.desc.canvas = new;
                Ok(())
            })
        });
        m.add_method("layer", |lua, _, (n, v): (String, Value)| {
            let (i, old) = attempt(lua, |w| {
                let d = &plane(w)?.desc;
                let i = d.layer(&n).map_err(err)?;
                Ok((i, d.layers[i].clone()))
            })?;
            let new = change(lua, &old, v, "canvas:layer")?;
            attempt(lua, |w| {
                let d = &mut plane(w)?.desc;
                d.layers = LayerDesc::swap(&d.layers, i, new).map_err(|e| err(e.context("canvas:layer")))?;
                Ok(())
            })
        });
        // Beim nächsten Bild ohne Fahrt beim Verfolgten sein
        m.add_method("jump", |lua, c, ()| turn(lua, c.0, |e| e.follow.jump()));
        // Leinwand mit der Kamera des Bildes n, ab 1, siehe cam:split
        m.add_method("camera", |lua, _, n: usize| {
            attempt(lua, |w| {
                plane(w)?;
                view_number(w, Some(n)).map(CanvasU)
            })
        });
        super::flat_map::methods(m);
        // Luft ändern: Nummer wie in der Szene ab 1
        m.add_method("air", |lua, _, (n, v): (usize, Value)| {
            let old = attempt(lua, |w| match plane(w)?.desc.airs.get(n.wrapping_sub(1)) {
                Some(a) => Ok(a.clone()),
                None => bad(format!("canvas:air: this scene has no [[air]] no. {n}")),
            })?;
            let new = change(lua, &old, v, "canvas:air")?;
            new.check().map_err(err)?;
            attempt(lua, |w| {
                plane(w)?.desc.airs[n - 1] = new;
                Ok(())
            })
        });
        // Wellen schlagen: Stelle, Breite, Tempo nach oben
        m.add_method("splash", |lua, _, (at, wide, vel): (V3, f32, f32)| {
            attempt(lua, |w| {
                for p in &mut plane(w)?.pools {
                    if p.top(at.0.x).is_some_and(|t| (t - at.0.y).abs() < wide + 1.0) {
                        p.splash(at.0.x, wide, vel);
                    }
                }
                Ok(())
            })
        });
        // Druckwelle im Bild: canvas:shock(pos, { strength = 1, size = 5, secs = 0.5 })
        m.add_method("shock", |lua, _, (at, v): (V3, Option<Value>)| {
            let s = v.map_or(Ok(Shock::default()), |v| change(lua, &Shock::default(), v, "canvas:shock"))?;
            attempt(lua, |w| {
                plane(w)?.shocks.push(Shock { at: at.0.truncate(), ..s });
                Ok(())
            })
        });
        // Sichtbarer Ausschnitt: links, unten, rechts, oben
        m.add_method("view", |lua, t, ()| {
            attempt(lua, |w| {
                let eye = eye(w, t.0, Eye2::clone)?;
                let out = w.pane_size(t.0, w.ui.size());
                let [a, b, c, d] = eye.frame(w.fit(eye.near(), 1.0, out));
                Ok((a, b, c, d))
            })
        });
    }
}

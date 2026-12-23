//! 2D: `canvas` mit Kamera, Licht und Ebenen, `v2(x, y)`, und was ein Bild an einem Ding kann.
use super::{
    R,
    access::{V3, attempt, with},
    entity::{Ent, field},
    error::{bad, err},
};
use crate::{
    flat::{Body2, Plane, Sprite},
    world::{Entity, World, merge},
};
use glam::{EulerRot, Quat, Vec3};
use mlua::{FromLua, IntoLua, Lua, LuaSerdeExt, UserData, UserDataFields, UserDataMethods, Value};
use serde::{Serialize, de::DeserializeOwned};
use skald_scene::flat2d::Mover;

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("v2", lua.create_function(|_, (x, y): (f32, f32)| Ok(V3(Vec3::new(x, y, 0.0))))?)?;
    lua.globals().set("canvas", CanvasU)
}
pub(super) fn plane(w: &mut World) -> R<&mut Plane> {
    match w.flat.as_deref_mut() {
        Some(p) => Ok(p),
        None => bad("canvas only exists in 2D scenes, those with a [canvas] table"),
    }
}
/// Nur ändern, was in der Tabelle steht
fn change<T: Serialize + DeserializeOwned>(lua: &Lua, old: &T, v: Value, what: &str) -> R<T> {
    let mut j = serde_json::to_value(old).map_err(mlua::Error::external)?;
    merge(&mut j, lua.from_value(v)?);
    serde_json::from_value(j).map_err(|e| mlua::Error::runtime(format!("{what}: {e}")))
}

pub(super) struct CanvasU;
impl UserData for CanvasU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("at", |lua, _| attempt(lua, |w| Ok(V3(plane(w)?.eye.at.extend(0.0)))));
        f.add_field_method_set("at", |lua, _, v: V3| {
            attempt(lua, |w| {
                let mut e = plane(w)?.eye.clone();
                e.at = v.0.truncate();
                w.show_eye(e);
                Ok(())
            })
        });
        f.add_field_method_get("zoom", |lua, _| attempt(lua, |w| Ok(plane(w)?.eye.zoom)));
        f.add_field_method_set("zoom", |lua, _, v: f32| {
            attempt(lua, |w| {
                let mut e = plane(w)?.eye.clone();
                e.zoom = v.clamp(0.05, 20.0);
                w.show_eye(e);
                Ok(())
            })
        });
        // Wem die Kamera folgt: Ding, Name oder nil
        f.add_field_method_get("gravity", |lua, _| attempt(lua, |w| Ok(plane(w)?.desc.canvas.gravity)));
        f.add_field_method_set("follow", |lua, _, v: Value| {
            let (id, name) = match &v {
                Value::Nil => (None, None),
                Value::UserData(u) => (Some(u.borrow::<Ent>()?.0), None),
                Value::String(s) => (None, Some(s.to_str()?.to_string())),
                v => return bad(format!("canvas.follow: expected an entity or a name, got {}", v.type_name())),
            };
            attempt(lua, |w| {
                let p = plane(w)?;
                p.eye.who = id;
                if id.is_none() && name.is_none() {
                    p.desc.canvas.follow = None;
                } else {
                    let d = p.desc.canvas.follow.get_or_insert_with(Default::default);
                    d.who = name.unwrap_or_default();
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
                plane(w)?.desc.layers[i] = new;
                Ok(())
            })
        });
        // Beim nächsten Bild ohne Fahrt beim Verfolgten sein
        m.add_method("jump", |lua, _, ()| {
            attempt(lua, |w| {
                plane(w)?.eye.follow.jump();
                Ok(())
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
        // Sichtbarer Ausschnitt: links, unten, rechts, oben
        m.add_method("view", |lua, _, ()| {
            attempt(lua, |w| {
                let eye = plane(w)?.eye.clone();
                let [a, b, c, d] = eye.frame(w.fit(eye.zoom, 1.0, w.ui.size()));
                Ok((a, b, c, d))
            })
        });
    }
}

fn sprite(e: &mut Entity) -> R<&mut Sprite> {
    match e.sprite.as_deref_mut() {
        Some(s) => Ok(s),
        None => bad(format!("'{}' has no sprite", e.name)),
    }
}
fn value<F: UserDataFields<Ent>, T: FromLua + IntoLua + 'static>(
    f: &mut F,
    name: &'static str,
    get: fn(&Sprite) -> T,
    set: fn(&mut Sprite, T),
) {
    field(f, name, move |e| sprite(e).map(|s| get(s)), move |e, v| sprite(e).map(|s| set(s, v)));
}
/// Läufer eines Dings in 2D
pub(super) fn mover(e: &Entity) -> Option<&Mover> {
    e.body2.as_ref()?.mover.as_ref()
}
fn body(e: &mut Entity) -> R<&mut Body2> {
    match e.body2.as_deref_mut() {
        Some(b) => Ok(b),
        None => bad(format!("'{}' has no body", e.name)),
    }
}
/// Wert eines Läufers
fn walker<F: UserDataFields<Ent>, T: FromLua + IntoLua + 'static>(
    f: &mut F,
    name: &'static str,
    get: fn(&Mover) -> T,
    set: fn(&mut Mover, T),
) {
    fn of(e: &mut Entity) -> R<&mut Mover> {
        let name = e.name.clone();
        match body(e)?.mover.as_mut() {
            Some(m) => Ok(m),
            None => bad(format!("the body of '{name}' is not a mover")),
        }
    }
    field(f, name, move |e| of(e).map(|m| get(m)), move |e, v| of(e).map(|m| set(m, v)));
}
pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    value(f, "flip", |s| s.desc.flip, |s, v| s.desc.flip = v);
    value(f, "flop", |s| s.desc.flop, |s, v| s.desc.flop = v);
    value(f, "alpha", |s| s.alpha, |s, v| s.alpha = v.clamp(0.0, 1.0));
    value(f, "order", |s| s.desc.order, |s, v| s.desc.order = v);
    // Vier Zahlen für den eigenen Shader
    value(f, "values", |s| s.desc.values, |s, v| s.desc.values = v);
    // Anteil unter Wasser, 0 bis 1
    field(f, "water", |e| Ok(body(e)?.wet), |_, _: f32| Ok(()));
    walker(f, "wall", |m| m.wall, |_, _| ());
    walker(f, "thin", |m| m.thin, |_, _| ());
    walker(f, "ceiling", |m| m.ceiling, |_, _| ());
    walker(f, "slope", |m| m.slope, |_, _| ());
    walker(f, "crushed", |m| m.crushed, |_, _| ());
    walker(f, "on_ground", |m| m.ground, |m, v| m.ground = v);
    // Durch dünne Böden fallen, solange es gilt
    walker(f, "drop", |m| m.drop, |m, v| m.drop = v);
    field(f, "gravity", |e| Ok(body(e)?.desc.gravity), |e, v| Ok(body(e)?.desc.gravity = v));
    // Größe des Körpers in Metern, für Ducken
    field(
        f,
        "size",
        |e| body(e).map(|b| V3(Vec3::new(b.desc.size[0], b.desc.size[1], 0.0))),
        |e, v: V3| Ok(body(e)?.desc.size = [v.0.x.max(0.05), v.0.y.max(0.05)]),
    );
    // Drehung in der Bildebene, gegen den Uhrzeiger
    let angle = |e: &mut Entity| Ok(e.rot.to_euler(EulerRot::YXZ).2.to_degrees());
    field(f, "angle", angle, |e, v: f32| {
        e.rot = Quat::from_rotation_z(v.to_radians());
        Ok(())
    });
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    let edit = |lua: &Lua, t: &Ent, f: &dyn Fn(&mut Sprite)| {
        attempt(lua, |w| match w.get_mut(t.0) {
            Some(e) => sprite(e).map(f),
            None => Ok(()),
        })
    };
    // Berühren sich die Körper?
    m.add_method("meets", |lua, t, o: Ent| with(lua, |w| w.meet2(t.0, o.0)));
    m.add_method("has_clip", |lua, t, n: String| {
        with(lua, |w| w.get(t.0).and_then(|e| e.sprite.as_ref()).is_some_and(|s| s.drawn.sheet.clip(&n).is_some()))
    });
    // Aufblitzen: Farbe wie auf dem Bildschirm, Sekunden
    m.add_method("flash", move |lua, t, (c, secs): (Option<[f32; 3]>, Option<f32>)| {
        let [r, g, b] = c.unwrap_or([1.0; 3]);
        edit(lua, t, &|s| (s.flash, s.fade) = ([r, g, b, 1.0], secs.unwrap_or(0.12)))
    });
    // Stauchen und strecken, es federt von selbst zurück
    m.add_method("squash", move |lua, t, (x, y): (f32, f32)| edit(lua, t, &|s| s.squash = [x, y]));
    m.add_method("outline", move |lua, t, (c, wide): (Option<[f32; 4]>, Option<f32>)| {
        edit(lua, t, &|s| (s.desc.outline, s.desc.outline_width) = (c, wide.unwrap_or(s.desc.outline_width)))
    });
    // Anderes Bild oder andere Einstellungen: e:sprite("open") oder e:sprite{ layer = "front" }
    m.add_method("sprite", |lua, t, v: Value| {
        let v = match v {
            Value::String(s) => {
                let t = lua.create_table()?;
                t.set("image", s)?;
                t.set("clip", "")?;
                Value::Table(t)
            }
            v => v,
        };
        let Some(old) = with(lua, |w| w.get(t.0).map(|e| e.sprite.as_ref().map(|s| s.desc.clone())))? else {
            return Ok(());
        };
        let new = change(lua, &old.unwrap_or_default(), v, "e:sprite")?;
        attempt(lua, |w| w.set_sprite(t.0, &new).map_err(err))
    });
}
/// `e:play` bei einem Bild. `None`: Das Ding hat keins
pub(super) fn play(w: &mut World, id: u32, clip: &str, speed: Option<f32>, again: bool) -> Option<R<f32>> {
    let s = w.get_mut(id)?.sprite.as_deref_mut()?;
    if let Some(v) = speed {
        s.play.speed = v.max(0.0);
    }
    Some(s.go(clip, again).map_err(err))
}

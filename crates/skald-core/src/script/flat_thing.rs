//! 2D: was ein Bild und ein Körper an einem Ding können.
use super::{
    R,
    access::{V3, attempt, with},
    entity::{Ent, field},
    error::{bad, err},
    flat::change,
};
use crate::{
    flat::{Body2, Sprite},
    world::{Entity, Look, World},
};
use glam::{EulerRot, Quat, Vec3};
use mlua::{FromLua, IntoLua, Lua, UserDataFields, UserDataMethods, Value};
use skald_scene::flat2d::Mover;

fn sprite(e: &mut Entity) -> R<&mut Sprite> {
    match e.sprite.as_deref_mut() {
        Some(s) => Ok(s),
        None => bad(format!("'{}' has no sprite", e.name)),
    }
}
fn drawn(e: &Entity) -> R<&Sprite> {
    e.sprite.as_deref().map_or_else(|| bad(format!("'{}' has no sprite", e.name)), Ok)
}
fn value<F: UserDataFields<Ent>, T: FromLua + IntoLua + 'static>(
    f: &mut F,
    name: &'static str,
    get: fn(&Sprite) -> T,
    set: fn(&mut Sprite, T),
) {
    field(f, name, move |e| drawn(e).map(get), move |e, v| sprite(e).map(|s| set(s, v)));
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
fn solid(e: &Entity) -> R<&Body2> {
    e.body2.as_deref().map_or_else(|| bad(format!("'{}' has no body", e.name)), Ok)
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
    fn read(e: &Entity) -> R<&Mover> {
        let none = || bad(format!("the body of '{}' is not a mover", e.name));
        solid(e)?.mover.as_ref().map_or_else(none, Ok)
    }
    field(f, name, move |e| read(e).map(get), move |e, v| of(e).map(|m| set(m, v)));
}
pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    value(f, "flip", |s| s.desc.flip, |s, v| s.desc.flip = v);
    value(f, "flop", |s| s.desc.flop, |s, v| s.desc.flop = v);
    value(f, "alpha", |s| s.alpha, |s, v| s.alpha = v.clamp(0.0, 1.0));
    value(f, "order", |s| s.desc.order, |s, v| s.desc.order = v);
    // Vier Zahlen für den eigenen Shader
    value(f, "values", |s| s.desc.values, |s, v| s.desc.values = v);
    // Anteil unter Wasser, 0 bis 1
    field(f, "water", |e| Ok(solid(e)?.wet), |_, _: f32| Ok(()));
    walker(f, "wall", |m| m.wall, |_, _| ());
    walker(f, "thin", |m| m.thin, |_, _| ());
    walker(f, "ceiling", |m| m.ceiling, |_, _| ());
    walker(f, "slope", |m| m.slope, |_, _| ());
    walker(f, "crushed", |m| m.crushed, |_, _| ());
    walker(f, "on_ground", |m| m.ground, |m, v| m.ground = v);
    // Durch dünne Böden fallen, solange es gilt
    f.add_field_method_set("drop", |lua, t, v: bool| {
        attempt(lua, |w| w.get_mut(t.0).map_or(Ok(()), |e| of(e).map(|m| m.drop = v)))
    });
    // Größe des Körpers in Metern, für Ducken
    field(
        f,
        "size",
        |e| solid(e).map(|b| V3(Vec3::new(b.desc.size[0], b.desc.size[1], 0.0))),
        |e, v: V3| Ok(body(e)?.desc.size = [v.0.x.max(0.05), v.0.y.max(0.05)]),
    );
    // Drehung in der Bildebene, gegen den Uhrzeiger
    let angle = |e: &Entity| Ok(e.rot.to_euler(EulerRot::YXZ).2.to_degrees());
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
    Some(s.go(clip, speed, again).map_err(err))
}
/// `e:look` bei einem Bild: Es dreht sich zur Seite, und wer Bilder für vier Richtungen hat (`idle_down`, `idle_side`,
/// `idle_up`), nimmt das passende. Ohne Ziel bleibt es, wie es steht, und ein Bild in einer räumlichen Szene immer
pub(super) fn look(w: &mut World, id: u32, at: Look) -> R<()> {
    let to = match at {
        Look::None => return Ok(()),
        Look::Entity(o) => match w.get(o) {
            Some(o) => o.pos,
            None => return Ok(()),
        },
        Look::At(p) => p,
    };
    if !w.is_flat() {
        return Ok(());
    }
    let Some(e) = w.get_mut(id) else { return Ok(()) };
    let way = to - e.pos;
    let Some(s) = e.sprite.as_deref_mut() else { return Ok(()) };
    let four = s.clip().rsplit_once('_').filter(|(_, side)| ["down", "side", "up"].contains(side));
    let mut aside = true;
    if let Some((what, _)) = four {
        aside = way.x.abs() >= way.y.abs();
        let clip = format!(
            "{what}_{}",
            if aside {
                "side"
            } else if way.y > 0.0 {
                "up"
            } else {
                "down"
            }
        );
        if s.drawn.sheet.clip(&clip).is_some() {
            s.go(&clip, None, false).map_err(err)?;
        }
    }
    if !aside || way.x.abs() > 0.05 {
        s.desc.flip = aside && way.x < 0.0;
    }
    Ok(())
}

//! Was ein Skript mit Figuren machen kann: laufen, Animationen, Blick, freie Körper, Angriffe.
use super::{
    R,
    access::{V3, attempt, table_or, with},
    entity::{Ent, field, handle, info},
    error::{bad, err},
    face, flat_puppet, flat_thing,
};
use crate::{
    scene::quat_deg,
    world::{Char, Entity, Look},
};
use mlua::{FromLua, IntoLua, Lua, Table, UserDataFields, UserDataMethods, Value};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct PlayOpts {
    fade: Option<f32>,
    speed: Option<f32>,
    start: f32,
    /// Am Ende stehen bleiben
    hold: bool,
    /// Nur Bilder in 2D: von vorn, auch wenn sie schon läuft
    again: bool,
}
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct AttackOpts {
    radius: Option<f32>,
    bone: Option<String>,
}

pub(super) fn figure(e: &mut Entity) -> R<&mut Char> {
    match e.char.as_mut() {
        Some(c) => Ok(c),
        None => bad(format!("'{}' is not a character", e.name)),
    }
}
fn read(e: &Entity) -> R<&Char> {
    e.char.as_deref().map_or_else(|| bad(format!("'{}' is not a character", e.name)), Ok)
}
/// Wert einer Figur. Bei anderen Dingen ein Fehler.
fn value<F: UserDataFields<Ent>, T: FromLua + IntoLua + 'static>(
    f: &mut F,
    name: &'static str,
    get: fn(&Char) -> T,
    set: fn(&mut Char, T),
) {
    field(f, name, move |e| read(e).map(get), move |e, v| figure(e).map(|c| set(c, v)));
}
/// Etwas mit der Figur machen. Gibt es das Ding nicht mehr, passiert nichts.
pub(super) fn edit(lua: &Lua, t: &Ent, f: impl FnOnce(&mut Char) -> R<()>) -> R<()> {
    attempt(lua, |w| match w.get_mut(t.0) {
        Some(e) => f(figure(e)?),
        None => Ok(()),
    })
}

pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    fn char(e: Option<&Entity>) -> Option<&Char> {
        e.and_then(|e| e.char.as_deref())
    }
    info(f, "grounded", |e| match e.and_then(flat_thing::mover) {
        Some(m) => m.ground,
        None => char(e).is_none_or(|c| c.grounded),
    });
    info(f, "sliding", |e| char(e).is_some_and(|c| c.stance.sliding));
    // Ding, auf dem sie steht, nil = Gelände oder Luft
    f.add_field_method_get("ground", |lua, t| {
        match with(lua, |w| {
            let e = w.get(t.0);
            e.and_then(flat_thing::mover).map_or_else(|| char(e).map_or(0, |c| c.stance.on), |m| m.on)
        })? {
            0 => Ok(Value::Nil),
            id => handle(lua, id),
        }
    });
    // Aktuelle Animation: Name, Zeit
    info(f, "clip", |e| match e.and_then(|e| e.sprite.as_ref()) {
        Some(s) => Some(s.clip().to_string()),
        None => char(e).and_then(|c| c.anim.current()).map(|x| x.0.to_string()),
    });
    info(f, "clip_time", |e| match e.and_then(|e| e.sprite.as_ref()) {
        Some(s) => s.play.time(&s.drawn.sheet.clips),
        None => char(e).and_then(|c| c.anim.current()).map_or(0.0, |x| x.1),
    });
    // Name der Grundhaltung, die `e:base` gesetzt hat
    info(f, "base_clip", |e| char(e).map(|c| c.anim.base.name.clone()));
    // In 2D die Geschwindigkeit des Körpers
    f.add_field_method_get("vel", |lua, t| {
        attempt(lua, |w| match (w.vel2(t.0), w.get(t.0)) {
            (Some(v), _) => Ok(V3(v.extend(0.0))),
            (_, Some(e)) => read(e).map(|c| V3(c.vel)),
            _ => bad("'vel' cannot be read: the entity no longer exists"),
        })
    });
    f.add_field_method_set("vel", |lua, t, v: V3| {
        attempt(lua, |w| match (w.vel2(t.0), w.get_mut(t.0)) {
            (Some(_), _) => Ok(w.set_vel2(t.0, v.0.truncate())),
            (_, Some(e)) => figure(e).map(|c| c.want = v.0),
            _ => bad("'vel' cannot be set: the entity no longer exists"),
        })
    });
    value(f, "jump", |c| c.vy, |c, v| (c.vy, c.grounded) = (v, false));
    // Gilt für Figuren und für Körper in 2D
    field(
        f,
        "gravity",
        |e| e.body2.as_ref().map_or_else(|| read(e).map(|c| c.gravity), |b| Ok(b.desc.gravity)),
        |e, v: f32| match &mut e.body2 {
            Some(b) => Ok(b.desc.gravity = v),
            None => figure(e).map(|c| c.gravity = v),
        },
    );
    // Fliegen: `vel` gilt auch senkrecht. Endet von selbst, wenn sie im Sinken den Boden oder das Wasser erreicht
    value(
        f,
        "flying",
        |c| c.stance.fly,
        |c, v| {
            if v && !c.stance.fly {
                c.vel.y = c.vy;
            } else if !v && c.stance.fly {
                (c.vy, c.vel.y, c.want.y) = (c.vel.y, 0.0, 0.0);
            }
            c.stance.fly = v;
        },
    );
    value(f, "accel", |c| c.accel, |c, v| c.accel = v.max(0.0));
    // Umriss beim Ducken: Anteil der Höhe
    value(f, "low", |c| c.low, |c, v| c.low = v.clamp(0.2, 1.0));
    info(f, "height", |e| char(e).map_or(0.0, |c| c.desc.height * e.map_or(1.0, |e| e.scale.y)));
    info(f, "radius", |e| char(e).map_or(0.0, |c| c.desc.radius * e.map_or(1.0, |e| e.scale.x)));
    value(f, "solid", |c| c.solid, |c, v| c.solid = v);
    value(f, "sinks", |c| c.sinks, |c, v| c.sinks = v);
    value(f, "hurtable", |c| c.hurtable, |c, v| c.hurtable = v);
    value(f, "frozen", |c| c.frozen, |c, v| c.frozen = v);
    value(f, "key_light", |c| c.key_light, |c, v| c.key_light = v.max(0.0));
    value(f, "root_scale", |c| c.root_scale, |c, v| c.root_scale = v);
    face::fields(f);
    value(f, "clip_speed", |c| c.anim.speed(), |c, v| c.anim.set_speed(v));
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    animation(m);
    body(m);
    fight(m);
    face::methods(m);
}

fn animation<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("play", |lua, t, (n, o): (String, Option<Table>)| {
        if with(lua, |w| w.get(t.0).is_some_and(|e| e.sprite.is_some()))? {
            let o: PlayOpts = table_or(lua, o)?;
            return with(lua, |w| flat_thing::play(w, t.0, &n, o.speed, o.again))?.unwrap_or(Ok(0.0));
        }
        let c = attempt(lua, |w| w.clip(t.0, &n).map_err(err))?;
        let (o, aim) = super::motion::aim(lua, &c, o)?;
        let o: PlayOpts = table_or(lua, o)?;
        attempt(lua, |w| {
            // Wer vorspult, landet am Ende oder mitten in einer der Runden
            let len = c.len;
            let start = if c.looped && o.start >= len { o.start % len.max(0.01) } else { o.start.min(len) };
            let sp = o.speed.unwrap_or(1.0);
            let f = figure(w.get_mut(t.0).unwrap())?;
            f.anim.play(c, o.fade.unwrap_or(0.14), sp, start, o.hold);
            aim(f);
            Ok(f.anim.left().unwrap_or((len - start) / sp.max(0.01)))
        })
    });
    m.add_method("stop", |lua, t, fade: Option<f32>| {
        if flat_puppet::drawn(lua, t)? {
            return flat_puppet::stop(lua, t);
        }
        edit(lua, t, |c| {
            c.anim.stop(fade.unwrap_or(0.2));
            Ok(())
        })
    });
    m.add_method("base", |lua, t, n: String| {
        attempt(lua, |w| {
            let c = w.clip(t.0, &n).map_err(err)?;
            let figure = figure(w.get_mut(t.0).unwrap())?;
            let new = figure.anim.base.name != c.name;
            figure.anim.set_base(c);
            // Heißt ein Zustand aus moves/ genauso, gilt beim Wechsel auch der
            if let Some(b) = figure.anim.motion.as_mut().filter(|_| new).and_then(|m| m.base.as_mut()) {
                b.enter(&n);
            }
            Ok(())
        })
    });
    m.add_method("events", |lua, t, n: String| {
        let c = attempt(lua, |w| w.clip(t.0, &n).map_err(err))?;
        let out = lua.create_table()?;
        for e in &c.events {
            let r = lua.create_table()?;
            (r.set("t", e.t)?, r.set("name", e.name.as_str())?, r.set("value", e.value)?);
            out.push(r)?;
        }
        Ok(out)
    });
}

/// Haltung, die ein Skript direkt bestimmt, und Fragen nach der Lage
fn body<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("look", |lua, t, at: Value| {
        let l = match &at {
            Value::Nil => Look::None,
            Value::UserData(u) => Look::Entity(u.borrow::<Ent>()?.0),
            v => Look::At(V3::from_lua(v.clone(), lua)?.0),
        };
        if with(lua, |w| w.is_flat() || w.get(t.0).is_some_and(|e| e.sprite.is_some()))? {
            return attempt(lua, |w| flat_thing::look(w, t.0, l));
        }
        edit(lua, t, |c| {
            c.look = l;
            Ok(())
        })
    });
    m.add_method("body", |lua, t, (pts, ups): (Vec<V3>, Option<Vec<V3>>)| {
        edit(lua, t, |c| {
            if c.anim.rig.free.is_none() {
                return bad("e:body needs a character with `body = \"…\"` in characters/");
            }
            if pts.len() < 2 {
                return bad("e:body needs at least two points, from neck to tail");
            }
            c.anim.line.at = pts.into_iter().map(|p| p.0).collect();
            c.anim.line.up = ups.unwrap_or_default().into_iter().map(|p| p.0).collect();
            Ok(())
        })
    });
    m.add_method("turn", |lua, t, (n, a, b, r): (String, Option<f32>, Option<f32>, Option<f32>)| {
        if flat_puppet::drawn(lua, t)? {
            return flat_puppet::turn(lua, t, &n, a);
        }
        edit(lua, t, |c| {
            let Some(k) = c.anim.rig.bone(&n) else { return bad(format!("there is no bone '{n}'")) };
            c.anim.line.turn.insert(k, quat_deg([a.unwrap_or(0.0), b.unwrap_or(0.0), r.unwrap_or(0.0)]));
            Ok(())
        })
    });
    // Passt sie mit dieser Höhe (Anteil) dorthin, wo sie steht?
    m.add_method("fits", |lua, t, (low, at): (Option<f32>, Option<V3>)| {
        attempt(lua, |w| {
            let Some(e) = w.get(t.0) else { return Ok(false) };
            let Some(c) = &e.char else { return bad(format!("'{}' is not a character", e.name)) };
            let mut b = c.build(t.0, e.scale.x);
            b.height = c.desc.height * e.scale.x * low.unwrap_or(1.0);
            Ok(w.phys.fits(&b, at.map_or(e.pos, |p| p.0)))
        })
    });
    m.add_method("bone", |lua, t, n: String| {
        if flat_puppet::drawn(lua, t)? {
            return flat_puppet::bone(lua, t, &n);
        }
        attempt(lua, |w| {
            let Some(e) = w.get_mut(t.0) else { return bad("the character no longer exists") };
            match figure(e)?.anim.bone_pos(&n) {
                Some(p) => Ok(V3(p)),
                None => bad(format!("there is no bone '{n}'")),
            }
        })
    });
}

fn fight<M: UserDataMethods<Ent>>(m: &mut M) {
    // Zucken. Mit einer Stelle gibt der Körperteil nach, der dort ist
    m.add_method("flinch", |lua, t, (d, at): (V3, Option<V3>)| {
        edit(lua, t, |c| {
            let d = d.0 * c.desc.hit.flinch;
            match at {
                _ if d == glam::Vec3::ZERO => {}
                Some(at) => c.anim.flinch_at(d, at.0),
                None => c.anim.flinch(d),
            }
            Ok(())
        })
    });
    // Treffer mit einem Stoß in Ns: Wucht, Richtung und Stelle entscheiden, was sie tut. Gibt zurück, was es war
    m.add_method("hit", |lua, t, (at, j): (V3, V3)| {
        attempt(lua, |w| w.hit(t.0, at.0, j.0).map(|r| r.name()).map_err(err))
    });
    m.add_method("blade", |lua, t, ()| {
        with(lua, |w| w.blade(t.0).map_or((None, None), |(a, b)| (Some(V3(a)), Some(V3(b)))))
    });
    // Schaden an: gibt eine Nummer zurück, die im hit-Ereignis wiederkommt
    m.add_method("attack", |lua, t, o: Option<Table>| {
        let o: AttackOpts = table_or(lua, o)?;
        attempt(lua, |w| w.start_attack(t.0, o.radius, o.bone.as_deref()).map_err(err))
    });
    m.add_method("attack_end", |lua, t, ()| {
        with(lua, |w| {
            if let Some(c) = w.get_mut(t.0).and_then(|e| e.char.as_mut()) {
                c.attack = None;
            }
        })
    });
}

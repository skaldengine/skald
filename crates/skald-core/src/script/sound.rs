//! `audio` und `music`: einmalige Klänge, Dauerklänge, Mischpult, Raum und Musik.
use super::{
    Ent, R,
    access::{V3, table_or, with},
    error::bad,
};
use crate::{
    acoustics::Route,
    audio::signs,
    world::{AudioCmd, Ring, Tune, World},
};
use glam::Vec3;
use mlua::{Either, FromLua, Lua, LuaSerdeExt, Table, UserData, UserDataMethods, Value};
use serde::Deserialize;
use skald_sound::mixer::Grid;

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("audio", AudioU)?;
    lua.globals().set("music", MusicU)?;
    // Ein Klang als Musik, mit weicher Überblendung. Ohne Namen blendet sie aus
    let play = lua.create_function(|lua, (name, vol, fade): (Option<String>, Option<f32>, Option<f32>)| {
        with(lua, |w| w.play_song(name, vol.unwrap_or(0.7), fade.unwrap_or(2.5)))
    })?;
    lua.globals().set("play_music", play)
}
/// Angaben zu einem Klang. `on` ist ein Ding, der Rest sind Zahlen und Vektoren
fn ring(lua: &Lua, o: Option<Table>) -> R<Ring> {
    let Some(t) = o else { return Ok(Ring::default()) };
    // Die Tabelle gehört dem Skript, `on` wird deshalb in einer Kopie herausgenommen
    let on: Option<Ent> = t.get("on")?;
    let copy = lua.create_table()?;
    for p in t.pairs::<Value, Value>() {
        let (k, v) = p?;
        if k.as_string().is_none_or(|k| k.as_bytes() != b"on") {
            copy.set(k, v)?;
        }
    }
    let mut r: Ring = table_or(lua, Some(copy))?;
    r.on = on.map(|e| e.0);
    Ok(r)
}
fn tell(lua: &Lua, c: AudioCmd) -> R<()> {
    with(lua, |w| w.audio.push(c))
}
/// Oberfläche unter einem Punkt oder von einem Ding
fn surface(w: &World, at: Either<Ent, V3>) -> String {
    let s = &w.book.surfaces;
    let (id, spot) = match at {
        Either::Left(e) => (e.0, w.get(e.0).map_or(Vec3::ZERO, |e| e.pos)),
        Either::Right(p) => {
            if w.depth(p.0.x, p.0.z) > 0.02 && w.surface(p.0.x, p.0.z) > p.0.y - 0.02 {
                return "water".into();
            }
            (w.below(p.0.x, p.0.z, p.0.y + 0.4).entity, p.0)
        }
    };
    match w.get(id).filter(|_| id != 0) {
        None => w.soil_at(spot),
        Some(e) => w.surface_of(s, e).map_or_else(|| w.scene.sound.walls.clone(), |i| s.get(i).name.clone()),
    }
}
pub(super) struct AudioU;
impl UserData for AudioU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("play", |lua, _, (name, o): (String, Option<Table>)| {
            tell(lua, AudioCmd::Play { name, how: ring(lua, o)? })
        });
        m.add_method("loop", |lua, _, (key, name, vol, fade, o): (String, String, f32, Option<f32>, Option<Table>)| {
            tell(lua, AudioCmd::Loop { key, name, vol, fade: fade.unwrap_or(1.0), how: ring(lua, o)? })
        });
        m.add_method("hit", |lua, _, (what, on, force, o): (String, Value, Option<f32>, Option<Table>)| {
            let surface = match on {
                Value::String(s) => s.to_str()?.to_string(),
                v => {
                    let at = Either::from_lua(v, lua)?;
                    with(lua, |w| surface(w, at))?
                }
            };
            tell(lua, AudioCmd::Hit { what, surface, force: force.unwrap_or(0.5), how: ring(lua, o)? })
        });
        m.add_method("surface", |lua, _, at: Either<Ent, V3>| with(lua, |w| surface(w, at)));
        m.add_method("snapshot", |lua, _, (name, weight, fade): (String, Option<f32>, Option<f32>)| {
            let known = with(lua, |w| w.book.desk.snapshots.contains_key(&name))?;
            if !known {
                return bad(format!("there is no [snapshot.{name}] in sound.toml"));
            }
            tell(lua, AudioCmd::Snapshot { name, weight: weight.unwrap_or(1.0), fade })
        });
        m.add_method("set", |lua, _, (name, value): (String, f32)| tell(lua, AudioCmd::Value { name, value }));
        // Sprachaufnahme zu einem Schlüssel: ihre Länge, nil = es gibt keine
        m.add_method("voice", |lua, _, (key, pos, vol): (String, Option<V3>, Option<f32>)| {
            with(lua, |w| {
                let (file, secs) = w.texts.voice(&key)?;
                w.audio.push(AudioCmd::Voice { file, pos: pos.map(|p| p.0), vol: vol.unwrap_or(1.0) });
                Some(secs)
            })
        });
        m.add_method("voice_stop", |lua, _, ()| tell(lua, AudioCmd::VoiceStop));
        m.add_method("stop_all", |lua, _, fade: Option<f32>| with(lua, |w| w.stop_sound(fade.unwrap_or(1.0))));
        m.add_method("portal", |lua, _, (name, open): (String, f32)| {
            let done = with(lua, |w| {
                w.renew_portals();
                let a = w.acoustics.as_mut()?;
                let p = a.portals.iter_mut().filter(|p| p.desc.name == name);
                Some(p.map(|p| p.open = open.clamp(0.0, 1.0)).count())
            })?;
            if done == Some(0) { bad(format!("there is no [[sound.portal]] called '{name}'")) } else { Ok(()) }
        });
        m.add_method("space", |lua, _, ()| {
            let r = with(lua, |w| w.acoustics.as_ref().map(|a| (a.here.room, a.walls())))?;
            let Some((r, walls)) = r else { return Ok(Value::Nil) };
            let t = lua.create_table()?;
            t.set("decay", r.decay.to_vec())?;
            (t.set("size", r.size)?, t.set("open", r.open)?, t.set("level", r.level)?, t.set("path", r.path)?);
            t.set("walls", walls.iter().map(|w| w.0).collect::<Vec<_>>())?;
            Ok(Value::Table(t))
        });
        m.add_method("path", |lua, _, (pos, size): (V3, Option<f32>)| {
            let h = with(lua, |w| {
                let a = w.acoustics.as_ref()?;
                let mut r = Route::default();
                let mut h = Default::default();
                // Ein paar Anläufe, denn der Weg um die Ecke wird gesucht
                for _ in 0..40 {
                    h = a.hear(w, None, pos.0, 0, size.unwrap_or(0.5), &mut r);
                }
                Some(h)
            })?;
            let Some(h) = h else { return Ok(Value::Nil) };
            let t = lua.create_table()?;
            (t.set("hidden", h.hidden)?, t.set("direct", h.direct.to_vec())?);
            if let Some((g, way, dir)) = h.around {
                (t.set("around", g.to_vec())?, t.set("way", way)?, t.set("dir", V3(dir))?);
            }
            Ok(Value::Table(t))
        });
        // Was in diesem Bild bisher zu hören ist, vom Ohr `at` aus, sonst von der Kamera
        m.add_method("heard", |lua, _, at: Option<V3>| {
            let all = with(lua, |w| signs(w, at.map_or_else(|| w.seen_from.unwrap_or(w.cam.pos), |p| p.0)))?;
            let list = lua.create_table_with_capacity(all.len(), 0)?;
            for s in all {
                let t = lua.create_table()?;
                (t.set("name", s.name)?, t.set("pos", V3(s.pos))?, t.set("loud", s.loud)?);
                (t.set("hidden", s.hidden)?, t.set("on", (s.on != 0).then_some(Ent(s.on)))?);
                list.push(t)?;
            }
            Ok(list)
        });
        m.add_method("measure", |lua, _, secs: Option<f32>| {
            let m = with(lua, |w| w.tape.as_ref().map(|t| t.measure(secs.unwrap_or(1.0))))?;
            m.map_or(Ok(Value::Nil), |m| {
                lua.to_value_with(&m, mlua::serde::SerializeOptions::new().serialize_none_to_null(false))
            })
        });
    }
}
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Start {
    fade: Option<f32>,
    part: Option<String>,
}
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Change {
    at: Grid,
    fade: Option<f32>,
}
fn tune(lua: &Lua, t: Tune) -> R<()> {
    with(lua, |w| w.play_tune(t))
}
pub(super) struct MusicU;
impl UserData for MusicU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("play", |lua, _, (name, o): (String, Option<Table>)| {
            let o: Start = table_or(lua, o)?;
            let known = with(lua, |w| w.book.music.get(&name).map(|m| o.part.as_ref().map(|p| m.index(p).err())))?;
            match known {
                None => bad(format!("music/{name}.toml is missing")),
                Some(Some(Some(e))) => bad(format!("music/{name}.toml: {e:#}")),
                _ => tune(lua, Tune::Play { name, fade: o.fade.unwrap_or(1.0), part: o.part }),
            }
        });
        m.add_method("part", |lua, _, (name, o): (String, Option<Table>)| {
            let o: Change = table_or(lua, o)?;
            tune(lua, Tune::Part { name, at: o.at, fade: o.fade.unwrap_or(0.4) })
        });
        m.add_method("intensity", |lua, _, x: f32| tune(lua, Tune::Level(x)));
        m.add_method("sting", |lua, _, name: String| tune(lua, Tune::Sting(name)));
        m.add_method("stop", |lua, _, fade: Option<f32>| tune(lua, Tune::Stop { fade: fade.unwrap_or(2.0) }));
    }
}

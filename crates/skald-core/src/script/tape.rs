//! `tape`: die letzten Sekunden behalten und noch einmal zeigen, siehe `crate::reel`.
use super::{
    R,
    access::{V3, with},
    entity::Ent,
    error::bad,
};
use mlua::{Function, Lua, LuaSerdeExt, Table, UserData, UserDataFields, UserDataMethods, Value};
use serde::Deserialize;

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("tape", TapeU)
}
pub(super) struct TapeU;

#[derive(Deserialize)]
#[serde(untagged)]
enum Pace {
    One(f32),
    Many(Vec<[f32; 2]>),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Show {
    ago: f32,
    secs: f32,
    speed: Option<Pace>,
}
impl UserData for TapeU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("time", |lua, _| with(lua, |w| w.tape_time().map(|t| w.time - t)));
        f.add_field_method_get("on", |lua, _| with(lua, |w| w.reel.is_some()));
        f.add_field_method_get("bytes", |lua, _| with(lua, |w| w.reel.as_ref().map_or(0, |r| r.bytes())));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("keep", |lua, _, secs: f32| with(lua, |w| w.keep_tape(secs)));
        m.add_method("play", |lua, _, t: Table| {
            // Figuren lassen sich nicht lesen wie Zahlen, sie kommen vorher heraus
            let hide: Vec<Ent> = t.get::<Option<_>>("hide")?.unwrap_or_default();
            let rest = lua.create_table()?;
            for p in t.clone().pairs::<String, Value>() {
                let (k, v) = p?;
                if k != "hide" {
                    rest.set(k, v)?;
                }
            }
            let s: Show = lua.from_value(Value::Table(rest))?;
            let hide = hide.into_iter().map(|e| e.0).collect();
            let pace = match s.speed {
                Some(Pace::One(k)) => vec![[0.0, k]],
                Some(Pace::Many(v)) => v,
                None => vec![],
            };
            if !with(lua, |w| w.play_tape(s.ago, s.secs, pace, hide))? {
                return bad("tape:play: nothing is recorded. Call tape:keep(12) in start()");
            }
            Ok(())
        });
        m.add_method("stop", |lua, _, ()| with(lua, |w| w.stop_tape()));
        m.add_method("note", |lua, _, (name, data): (String, Value)| {
            let data = lua.from_value(data)?;
            with(lua, |w| w.note_tape(name, data))
        });
        m.add_method("pose", |lua, _, (e, ago): (Ent, f32)| {
            let Some((p, yaw)) = with(lua, |w| w.tape_pose(e.0, w.time - ago))? else { return Ok(None) };
            let t = lua.create_table()?;
            t.set("pos", V3(p))?;
            t.set("yaw", yaw)?;
            Ok(Some(t))
        });
        // Teilchen und Bänder aus `f` gehören zur Vorführung, nicht zur Gegenwart
        m.add_method("into", |lua, _, f: Function| {
            let swapped = with(lua, |w| w.swap_fx())?;
            let r = f.call::<()>(());
            if swapped {
                with(lua, |w| w.swap_fx())?;
            }
            r
        });
    }
}

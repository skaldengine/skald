//! `audio`: einmalige Klänge, Dauerklänge und Musik.
use super::{
    R,
    access::{V3, table_or, with},
};
use crate::world::AudioCmd;
use glam::Vec3;
use mlua::{Lua, Table, UserData, UserDataMethods};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct SoundOpts {
    pos: Option<Vec3>,
    vol: Option<f32>,
    pitch: Option<f32>,
    /// Hörweite in Metern
    range: Option<f32>,
}

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("audio", AudioU)
}
struct AudioU;
impl UserData for AudioU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("play", |lua, _, (name, o): (String, Option<Table>)| {
            let o: SoundOpts = table_or(lua, o)?;
            let (vol, pitch, range) = (o.vol.unwrap_or(1.0), o.pitch.unwrap_or(1.0), o.range.unwrap_or(30.0));
            with(lua, |w| w.audio.push(AudioCmd::Play { name, pos: o.pos, vol, pitch, range }))
        });
        m.add_method("loop", |lua, _, (key, name, vol, fade, o): (String, String, f32, Option<f32>, Option<Table>)| {
            let o: SoundOpts = table_or(lua, o)?;
            let (fade, range) = (fade.unwrap_or(1.0), o.range.unwrap_or(20.0));
            with(lua, |w| w.audio.push(AudioCmd::Loop { key, name, vol, fade, pos: o.pos, range }))
        });
        // Sprachaufnahme zu einem Schlüssel: ihre Länge, nil = es gibt keine
        m.add_method("voice", |lua, _, (key, pos, vol): (String, Option<V3>, Option<f32>)| {
            with(lua, |w| {
                let (file, secs) = w.texts.voice(&key)?;
                w.audio.push(AudioCmd::Voice { file, pos: pos.map(|p| p.0), vol: vol.unwrap_or(1.0) });
                Some(secs)
            })
        });
        m.add_method("voice_stop", |lua, _, ()| with(lua, |w| w.audio.push(AudioCmd::VoiceStop)));
        m.add_method("stop_all", |lua, _, fade: Option<f32>| {
            with(lua, |w| w.audio.push(AudioCmd::StopAll { fade: fade.unwrap_or(1.0) }))
        });
    }
}

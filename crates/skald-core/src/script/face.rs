//! Gesicht einer Figur im Skript: `e:express`, `e:face`, `e:shape`, `e:say`, `e:hush`, `e.speaking`.
use super::{
    R,
    access::{attempt, table_or},
    entity::{Ent, info},
    error::{bad, err},
};
use crate::{
    assets::voice_name,
    face::{Face, Talk},
    world::{AudioCmd, Entity, Event, Ring, World},
};
use glam::Vec3;
use mlua::{Table, UserDataFields, UserDataMethods};
use serde::Deserialize;
use skald_asset::speech::lips_of;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct SayOpts {
    /// Für Untertitel: kommt im Ereignis `say` an
    text: Option<String>,
    vol: Option<f32>,
    pitch: Option<f32>,
    range: Option<f32>,
    /// Der Ton läuft schon woanders, etwa als Stimme eines Gesprächs: nur die Lippen. Ohne Aufnahme bleiben sie still
    sound: Option<bool>,
    /// Dauer dieses Tons in Sekunden
    time: Option<f32>,
    /// Ohne Aufnahme: so lange steht die Zeile, in Sekunden
    time: Option<f32>,
    /// false: nur die Lippen, den Klang spielt schon jemand anders
    sound: Option<bool>,
}

fn face(e: &mut Entity) -> R<&mut Face> {
    let name = e.name.clone();
    match e.char.as_mut().map(|c| c.face.as_deref_mut()) {
        Some(Some(f)) => Ok(f),
        Some(None) => bad(format!(
            "'{name}' has no face. Its model needs morph targets, or characters/<name>.toml needs face = \"…\""
        )),
        None => bad(format!("'{name}' is not a character")),
    }
}
/// Etwas mit dem Gesicht machen. Gibt es das Ding nicht mehr, passiert nichts.
fn edit(w: &mut World, id: u32, f: impl FnOnce(&mut Face) -> anyhow::Result<()>) -> R<()> {
    match w.get_mut(id) {
        Some(e) => f(face(e)?).map_err(err),
        None => Ok(()),
    }
}

pub(super) fn fields<F: UserDataFields<Ent>>(f: &mut F) {
    info(f, "speaking", |e| {
        let f = e.and_then(|e| e.char.as_ref()).and_then(|c| c.face.as_ref());
        f.and_then(|f| f.talk.as_ref()).map(|t| t.name.clone())
    });
}
pub(super) fn methods<M: UserDataMethods<Ent>>(m: &mut M) {
    m.add_method("express", |lua, t, (n, strength, fade): (Option<String>, Option<f32>, Option<f32>)| {
        let fade = fade.unwrap_or(0.4);
        attempt(lua, |w| {
            edit(w, t.0, |f| match &n {
                Some(n) => f.express(n, strength.unwrap_or(1.0), fade),
                None => {
                    f.relax(fade);
                    Ok(())
                }
            })
        })
    });
    // Einzelne Formen, FACS-Einheiten und Werte der Haut
    m.add_method("face", |lua, t, o: Table| {
        let all = o.pairs::<String, f32>().collect::<R<Vec<_>>>()?;
        attempt(lua, |w| edit(w, t.0, |f| all.iter().try_for_each(|(n, v)| f.set(n, *v))))
    });
    m.add_method("shape", |lua, t, n: String| {
        attempt(lua, |w| match w.get_mut(t.0) {
            Some(e) => face(e)?.get(&n).map_err(err),
            None => Ok(0.0),
        })
    });
    m.add_method("say", |lua, t, (name, o): (String, Option<Table>)| {
        let o: SayOpts = table_or(lua, o)?;
        attempt(lua, |w| say(w, t.0, name, o))
    });
    m.add_method("hush", |lua, t, ()| {
        attempt(lua, |w| {
            if let Some(f) = w.get_mut(t.0).and_then(|e| e.char.as_mut()).and_then(|c| c.face.as_deref_mut()) {
                f.talk = None;
            }
            Ok(())
        })
    });
}
/// Sprechen: mit einer Aufnahme aus `speech/` oder `voice/`, sonst bewegt der Text allein die Lippen. Wer kein Gesicht
/// hat, ist nur zu hören. Liefert die Dauer in Sekunden.
fn say(w: &mut World, id: u32, name: String, o: SayOpts) -> R<f32> {
    let voice = if w.speech.contains_key(&name) { None } else { w.texts.voice(&name) };
    let known = voice.as_ref().map_or(Some(name.clone()), |v| voice_name(&v.0));
    let lips = known.and_then(|n| w.speech.get(&n)).cloned();
    let recorded = lips.is_some() || voice.is_some();
    if !recorded && o.text.is_none() {
        return bad(format!(
            "there is no speech '{name}'. Put {name}.wav or {name}.ogg into the folder speech/ of the game, or pass a text"
        ));
    }
    let lang = w.texts.language();
    let Some(e) = w.get_mut(id) else { return Ok(0.0) };
    let head = e.char.as_ref().and_then(|c| c.anim.bone_pos("head")).unwrap_or(e.pos + Vec3::Y * 1.6);
    let at = e.pos;
    let pitch = o.pitch.unwrap_or(1.0).max(0.05);
    let text = o.text.unwrap_or_default();
    let lips = lips.unwrap_or_else(|| lips_of(&text, &lang, voice.as_ref().map(|v| v.1).or(o.time)).into());
    let secs = lips.len() / pitch;
    if let Some(f) = e.char.as_mut().and_then(|c| c.face.as_deref_mut()) {
        f.talk = Some(Talk::new(&name, lips, pitch));
    }
    if o.sound == Some(false) {
        return Ok(secs);
    }
    let vol = o.vol.unwrap_or(1.0);
    match voice {
        Some((file, _)) => w.audio.push(AudioCmd::Voice { file, pos: Some(head), vol }),
        None if recorded => {
            // Bleibt am Mund, auch wenn die Figur geht
            let how = Ring {
                on: Some(id),
                pos: Some(head - at),
                vol: Some(vol),
                pitch: Some(pitch),
                range: Some(o.range.unwrap_or(30.0)),
                bus: Some("voice".into()),
                ..Ring::default()
            };
            w.audio.push(AudioCmd::Play { name: name.clone(), how });
        }
        None => {}
    }
    w.events.push(Event::Say { entity: id, sound: name, text, secs });
    Ok(secs)
}

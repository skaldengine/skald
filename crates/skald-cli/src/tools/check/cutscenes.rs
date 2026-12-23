//! Zwischensequenzen prüfen: vollständige Einstellungen, aufsteigende Zeiten, bekannte Ereignisse und Klänge.
use super::{Errors, sounds::Sounds};
use skald_core::{
    assets::Assets,
    scene::{CutDesc, CutFace, ShotDesc, TrackDesc},
    world::Moods,
};
use std::collections::BTreeMap;

/// `hooks`: angemeldete Ereignisse, `None`, wenn ein Skript Namen erst zur Laufzeit bildet
pub fn cutscenes(a: &Assets, sounds: &Sounds, hooks: Option<&[String]>, err: &mut Errors) {
    let moods = Moods::load(a).unwrap_or_else(|e| {
        err.insert(format!("{e:#}"));
        Moods::default()
    });
    let speech = a.cook.speeches();
    for c in a.list("cutscenes", "toml") {
        let file = format!("cutscenes/{c}.toml");
        match a.toml::<CutDesc>(&file) {
            Ok(d) => {
                if let Err(e) = d.check() {
                    err.insert(format!("{file}: {e}"));
                }
                for t in &d.track {
                    track(t, &file, sounds, err);
                }
                for (i, s) in d.shot.iter().enumerate() {
                    let at = format!("{file}: [[shot]] no. {}", i + 1);
                    shot(s, hooks, &at, err);
                    let named = s.key.iter().map(|k| &k.mood).chain([&s.mood]).flatten().filter(|m| !m.is_empty());
                    for e in named.filter_map(|m| moods.check(m).err()) {
                        err.insert(format!("{at}: {e}"));
                    }
                }
                d.shot.iter().flat_map(|s| &s.sound).for_each(|s| sounds.check(&s.name, &file, err));
                d.shot.iter().flat_map(|s| &s.face).for_each(|f| face(f, &speech, &file, err));
            }
            Err(e) => drop(err.insert(format!("{e:#}"))),
        }
    }
}
/// Aufnahmen müssen da sein. Ausdrücke kennt erst das Gesicht der Figur, ein falscher Name fällt beim Abspielen auf.
fn face<T>(f: &CutFace, speech: &BTreeMap<String, T>, file: &str, err: &mut Errors) {
    if let Some(n) = f.say.as_ref().filter(|n| !speech.contains_key(*n)) {
        err.insert(format!("{file}: there is no speech '{n}'. Put {n}.wav into the folder speech/ of the game"));
    }
}
fn track(t: &TrackDesc, file: &str, sounds: &Sounds, err: &mut Errors) {
    match t {
        TrackDesc::Sound(t) => t.key.iter().for_each(|k| sounds.check(&k.name, file, err)),
        TrackDesc::Env(t) => {
            let have = serde_json::to_value(skald_render::Env::default()).unwrap_or_default();
            for n in t.key.iter().flat_map(|k| k.env.keys()).filter(|n| have.get(n.as_str()).is_none()) {
                err.insert(format!("{file}: env.{n} does not exist"));
            }
        }
        _ => {}
    }
}
fn shot(s: &ShotDesc, hooks: Option<&[String]>, at: &str, err: &mut Errors) {
    if let (Some(e), Some(h)) = (&s.event, hooks)
        && !h.contains(e)
    {
        err.insert(format!("{at}: no script registers the event '{e}' with story.hook(\"{e}\", …)"));
    }
}

//! Zwischensequenzen prüfen: vollständige Einstellungen, aufsteigende Zeiten, bekannte Ereignisse und Klänge.
use super::{Errors, sounds::Sounds};
use skald_core::{
    assets::Assets,
    effects::Library,
    scene::{CutDesc, CutFace, ShotDesc, TrackDesc},
    world::Moods,
};
use std::collections::{BTreeMap, BTreeSet};

/// Was eine Spur beim Namen nennen kann
struct Known<'a> {
    sounds: &'a Sounds,
    speech: BTreeSet<String>,
    /// `None`: Die Effekte haben selbst einen Fehler, den meldet eine andere Prüfung
    effects: Option<Library>,
    /// Zwischenszenen und welche sie über `kind = "scene"` nennen
    scenes: BTreeMap<String, Vec<String>>,
}

/// `hooks`: angemeldete Ereignisse, `None`, wenn ein Skript Namen erst zur Laufzeit bildet
pub fn cutscenes(a: &Assets, sounds: &Sounds, hooks: Option<&[String]>, err: &mut Errors) {
    let moods = Moods::load(a).unwrap_or_else(|e| {
        err.insert(format!("{e:#}"));
        Moods::default()
    });
    let mut k = Known {
        sounds,
        speech: a.cook.speeches().into_keys().collect(),
        effects: Library::load(a).ok(),
        scenes: BTreeMap::new(),
    };
    for c in a.list("cutscenes", "toml") {
        let named = a.toml::<CutDesc>(&format!("cutscenes/{c}.toml")).map(|d| others(&d)).unwrap_or_default();
        k.scenes.insert(c, named);
    }
    for c in k.scenes.keys() {
        let file = format!("cutscenes/{c}.toml");
        match a.toml::<CutDesc>(&file) {
            Ok(d) => {
                if let Err(e) = d.check() {
                    err.insert(format!("{file}: {e}"));
                }
                for t in &d.track {
                    track(t, &file, &k, err);
                }
                if circles(&k.scenes, c, c, 0) {
                    err.insert(format!("{file}: its tracks of kind 'scene' lead back to itself"));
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
                d.shot.iter().flat_map(|s| &s.face).for_each(|f| face(f, &k, &file, err));
            }
            Err(e) => drop(err.insert(format!("{e:#}"))),
        }
    }
}
/// Aufnahmen müssen da sein. Ausdrücke kennt erst das Gesicht der Figur, ein falscher Name fällt beim Abspielen auf.
fn face(f: &CutFace, k: &Known, file: &str, err: &mut Errors) {
    said(f.say.as_ref(), k, file, err);
}
fn said(n: Option<&String>, k: &Known, file: &str, err: &mut Errors) {
    if let Some(n) = n.filter(|n| !k.speech.contains(*n)) {
        err.insert(format!("{file}: there is no speech '{n}'. Put {n}.wav into the folder speech/ of the game"));
    }
}
/// Szenen, deren Spuren diese mitspielt
fn others(d: &CutDesc) -> Vec<String> {
    let mut out = vec![];
    for t in &d.track {
        if let TrackDesc::Scene(t) = t {
            out.extend(t.key.iter().map(|k| k.name.clone()));
        }
    }
    out
}
fn circles(all: &BTreeMap<String, Vec<String>>, from: &str, to: &str, deep: usize) -> bool {
    deep <= all.len() && all.get(from).is_some_and(|l| l.iter().any(|n| n == to || circles(all, n, to, deep + 1)))
}
fn track(t: &TrackDesc, file: &str, known: &Known, err: &mut Errors) {
    match t {
        TrackDesc::Sound(t) => t.key.iter().for_each(|k| known.sounds.check(&k.name, file, err)),
        TrackDesc::Actor(t) => t.key.iter().for_each(|k| said(k.say.as_ref(), known, file, err)),
        TrackDesc::Fx(t) => {
            for n in t.key.iter().filter_map(|k| k.effect.as_ref()) {
                if let Some(e) = known.effects.as_ref().and_then(|l| l.get(n).err()) {
                    err.insert(format!("{file}: {e}"));
                }
            }
        }
        TrackDesc::Scene(t) => {
            for n in t.key.iter().map(|k| &k.name).filter(|n| !known.scenes.contains_key(*n)) {
                err.insert(format!("{file}: there is no cutscenes/{n}.toml, which a track of kind 'scene' names"));
            }
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_scenes_that_play_each_other() {
        let all = |t: &[(&str, &[&str])]| -> BTreeMap<String, Vec<String>> {
            t.iter().map(|(n, l)| (n.to_string(), l.iter().map(|s| s.to_string()).collect())).collect()
        };
        let m = all(&[("a", &["b"]), ("b", &["c"]), ("c", &["a"]), ("d", &["b"]), ("e", &[])]);
        assert!(["a", "b", "c"].iter().all(|n| circles(&m, n, n, 0)));
        assert!(["d", "e"].iter().all(|n| !circles(&m, n, n, 0)));
    }
}

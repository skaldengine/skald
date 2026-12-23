//! Zwischensequenzen prüfen: vollständige Einstellungen, aufsteigende Zeiten, bekannte Ereignisse und Klänge.
use super::{Errors, sounds::Sounds};
use skald_core::{
    assets::Assets,
    scene::{CutDesc, ShotDesc},
    world::Moods,
};

/// `hooks`: angemeldete Ereignisse, `None`, wenn ein Skript Namen erst zur Laufzeit bildet
pub fn cutscenes(a: &Assets, sounds: &Sounds, hooks: Option<&[String]>, err: &mut Errors) {
    let moods = Moods::load(a).unwrap_or_else(|e| {
        err.insert(format!("{e:#}"));
        Moods::default()
    });
    for c in a.list("cutscenes", "toml") {
        let file = format!("cutscenes/{c}.toml");
        match a.toml::<CutDesc>(&file) {
            Ok(d) => {
                for (i, s) in d.shot.iter().enumerate() {
                    let at = format!("{file}: [[shot]] no. {}", i + 1);
                    shot(s, hooks, &at, err);
                    let named = s.key.iter().map(|k| &k.mood).chain([&s.mood]).flatten().filter(|m| !m.is_empty());
                    for e in named.filter_map(|m| moods.check(m).err()) {
                        err.insert(format!("{at}: {e}"));
                    }
                }
                d.shot.iter().flat_map(|s| &s.sound).for_each(|s| sounds.check(&s.name, &file, err));
            }
            Err(e) => drop(err.insert(format!("{e:#}"))),
        }
    }
}
fn shot(s: &ShotDesc, hooks: Option<&[String]>, at: &str, err: &mut Errors) {
    if s.key.is_empty() && (s.time.is_none() || s.from.is_none() || s.look.is_none()) {
        err.insert(format!("{at} needs time, from and look, or a flight in key"));
    }
    if !s.key.is_empty() && s.key.iter().filter(|k| k.pos.is_some()).count() < 2 {
        err.insert(format!("{at}: key needs at least two points with pos"));
    }
    if s.key.windows(2).any(|w| w[1].t <= w[0].t) {
        err.insert(format!("{at}: the times in key must ascend"));
    }
    if let (Some(e), Some(h)) = (&s.event, hooks)
        && !h.contains(e)
    {
        err.insert(format!("{at}: no script registers the event '{e}' with story.hook(\"{e}\", …)"));
    }
}

//! Welche Klänge es gibt und ob ein genannter dabei ist.
use super::Errors;
use skald_core::{assets::Assets, audio::book::Book, files, scene::SceneDesc};
use skald_sound::{clip, synth};
use std::collections::BTreeSet;

pub struct Sounds(BTreeSet<String>);
impl Sounds {
    /// Jeder Name zählt auch ohne die Nummer am Ende: `schritt_1` und `schritt_2` heißen im Skript `schritt`
    pub fn find(a: &Assets) -> Self {
        let mut all = BTreeSet::new();
        for d in a.sounds() {
            for f in files::list(d) {
                if !f.extension().is_some_and(|x| clip::KINDS.iter().any(|k| x == *k)) {
                    continue;
                }
                let n = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                all.insert(n.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_').to_string());
                all.insert(n);
            }
        }
        Self(all)
    }
    /// Alle Klänge, die `sound.toml`, `music/` und die Szenen nennen
    pub fn named(&self, a: &Assets, err: &mut Errors) {
        let book = match Book::load(a) {
            Ok(b) => b,
            Err(e) => {
                err.insert(format!("{e:#}"));
                return;
            }
        };
        book.named().iter().for_each(|(n, at)| self.check(n, at, err));
        for s in a.list("scenes", "toml") {
            let at = format!("scenes/{s}.toml");
            let Ok(d) = SceneDesc::load(a, &s) else { continue };
            let own = |n: &str| book.sound.get(n).is_some_and(|r| !r.files.is_empty());
            d.sound.named().filter(|n| !own(n)).for_each(|n| self.check(n, &at, err));
            for n in [&d.sound.ground, &d.sound.walls] {
                if book.surfaces.index(n).is_none() {
                    err.insert(format!("{at}: there is no surface '{n}'. Available: {}", book.surfaces.names()));
                }
            }
        }
    }
    /// Hat das Spiel Klänge, aber diesen nicht? Gerechnete gibt es immer
    pub fn lacks(&self, n: &str) -> bool {
        !n.starts_with(synth::PREFIX) && !self.0.is_empty() && !self.0.contains(n)
    }
    /// `at`: wo der Klang genannt wird. Ganz ohne Klänge wird nichts gemeldet.
    pub fn check(&self, n: &str, at: &str, err: &mut Errors) {
        if let Some(k) = n.strip_prefix(synth::PREFIX) {
            if !synth::names().any(|n| n == k) {
                let have: Vec<_> = synth::names().collect();
                err.insert(format!("{at}: there is no sound '{n}'. After synth: these work: {}", have.join(", ")));
            }
            return;
        }
        if self.lacks(n) {
            err.insert(format!("{at}: sound '{n}' is neither in sounds/ nor in cache/art/sounds"));
        }
    }
}

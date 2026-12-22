//! Welche Klänge es gibt und ob ein genannter dabei ist.
use super::Errors;
use skald_core::assets::Assets;
use std::collections::BTreeSet;

pub struct Sounds(BTreeSet<String>);
impl Sounds {
    /// Jeder Name zählt auch ohne die Nummer am Ende: `schritt_1` und `schritt_2` heißen im Skript `schritt`
    pub fn find(a: &Assets) -> Self {
        let mut all = BTreeSet::new();
        for d in a.sounds() {
            for f in std::fs::read_dir(d).into_iter().flatten().flatten().map(|f| f.path()) {
                if !f.extension().is_some_and(|x| x == "wav" || x == "ogg") {
                    continue;
                }
                let n = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                all.insert(n.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_').to_string());
                all.insert(n);
            }
        }
        Self(all)
    }
    /// `at`: wo der Klang genannt wird. Ganz ohne Klänge wird nichts gemeldet.
    pub fn check(&self, n: &str, at: &str, err: &mut Errors) {
        if !self.0.is_empty() && !self.0.contains(n) {
            err.insert(format!("{at}: sound '{n}' is neither in sounds/ nor in cache/art/sounds"));
        }
    }
}

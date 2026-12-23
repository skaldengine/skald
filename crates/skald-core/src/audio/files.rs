//! Klangdateien finden und laden. Mehrere Fassungen `<name>_1.wav`, `<name>_2.wav` … wechseln sich ab.
use super::Audio;
use crate::files;
use kira::sound::static_sound::StaticSoundData;
use rayon::prelude::*;
use std::{
    collections::BTreeMap,
    io::Cursor,
    path::{Path, PathBuf},
};

type Sounds = BTreeMap<String, Vec<StaticSoundData>>;

/// Klänge eines Ordners, ohne die Namen, die es schon gibt.
fn read(dir: &Path, found: &Sounds) -> Sounds {
    let all: Vec<_> = files::list(dir)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|x| x == "wav" || x == "ogg"))
        // Sprache hat keine Fassungen, dort gehört die Nummer zum Namen
        .map(|p| (if dir.ends_with("speech") { stem(&p) } else { name(&p) }, p))
        .filter(|(n, _)| !found.contains_key(n))
        .collect();
    let mut here = Sounds::new();
    for (n, s) in all.into_par_iter().filter_map(|(n, p)| Some((n, load(&p)?))).collect::<Vec<_>>() {
        here.entry(n).or_default().push(s);
    }
    here
}
fn stem(p: &Path) -> String {
    p.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}
/// Name des Klangs ohne die Nummer seiner Fassung
fn name(p: &Path) -> String {
    let stem = stem(p);
    match stem.rsplit_once('_') {
        Some((n, k)) if k.parse::<u32>().is_ok() => n.to_string(),
        _ => stem,
    }
}
fn load(p: &Path) -> Option<StaticSoundData> {
    let r = files::read(p).map_err(|e| e.to_string());
    let r = r.and_then(|b| StaticSoundData::from_cursor(Cursor::new(b)).map_err(|e| format!("{}: {e}", p.display())));
    r.inspect_err(|e| log::warn!("{e}")).ok()
}

impl Audio {
    /// Alle Klänge (neu) laden. Gibt es einen Namen in mehreren Ordnern, zählt der erste.
    pub fn load(&mut self, dirs: &[PathBuf]) {
        let mut found = Sounds::new();
        for d in dirs {
            let here = read(d, &found);
            found.extend(here);
        }
        self.sounds = found.into_iter().collect();
        self.missing.clear();
    }
    pub fn names(&self) -> Vec<String> {
        let mut v: Vec<_> = self.sounds.keys().cloned().collect();
        v.sort();
        v
    }
    /// Nächste Fassung eines Klangs. Fehlt er, wird das einmal gemeldet.
    pub(super) fn pick(&mut self, n: &str) -> Option<StaticSoundData> {
        self.turn = self.turn.wrapping_add(1);
        let Some(v) = self.sounds.get(n) else {
            if !self.missing.iter().any(|m| m == n) {
                log::warn!("Sound '{n}' is missing (sounds/{n}.wav in the game or in cache/art)");
                self.missing.push(n.into());
            }
            return None;
        };
        Some(v[self.turn % v.len()].clone())
    }
}

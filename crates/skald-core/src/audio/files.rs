//! Klangdateien finden und laden. Mehrere Fassungen `<name>_1.wav`, `<name>_2.wav` … wechseln sich ab.
use super::Audio;
use kira::sound::static_sound::StaticSoundData;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

type Sounds = BTreeMap<String, Vec<StaticSoundData>>;

/// Klänge eines Ordners, ohne die Namen, die es schon gibt.
fn read(dir: &Path, found: &Sounds) -> Sounds {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "wav" || x == "ogg"))
        .collect();
    files.sort();
    let mut here = Sounds::new();
    for p in files {
        let stem = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let name = match stem.rsplit_once('_') {
            Some((n, k)) if k.parse::<u32>().is_ok() => n.to_string(),
            _ => stem,
        };
        if found.contains_key(&name) {
            continue;
        }
        match StaticSoundData::from_file(&p) {
            Ok(s) => here.entry(name).or_default().push(s),
            Err(e) => log::warn!("{}: {e}", p.display()),
        }
    }
    here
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

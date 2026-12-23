//! Alle Messungen eines Spiels, eine Zeile JSON je Messung. So fällt auf, was langsam wird, auch innerhalb der Grenzen.
use crate::Measured;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    path::{Path, PathBuf},
};

/// So viele Zeilen bleiben, die ältesten gehen
const KEEP: usize = 5000;
/// Mit so vielen früheren wird verglichen
const LOOK: usize = 7;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// Sekunden seit 1970
    pub when: u64,
    /// Womit gemessen wurde: `test`, `bench`, `perf`
    pub kind: String,
    pub scene: String,
    /// Testspieler, Bildgröße, Qualität: Nur Messungen unter gleichen Umständen lassen sich vergleichen
    pub setup: String,
    pub machine: String,
    /// Stand des Quelltexts, falls bekannt
    #[serde(default)]
    pub commit: String,
    #[serde(flatten)]
    pub got: Measured,
}
impl Entry {
    fn same(&self, o: &Entry) -> bool {
        (&self.kind, &self.scene, &self.setup, &self.machine) == (&o.kind, &o.scene, &o.setup, &o.machine)
    }
}
pub struct History {
    path: PathBuf,
    pub all: Vec<Entry>,
}
impl History {
    /// Zeilen, die niemand mehr lesen kann, fallen weg
    pub fn open(path: &Path) -> Self {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        Self { path: path.into(), all: text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect() }
    }
    pub fn add(&mut self, e: Entry) -> Result<()> {
        let line = serde_json::to_string(&e)?;
        self.all.push(e);
        let what = || format!("writing {}", self.path.display());
        std::fs::create_dir_all(self.path.parent().unwrap_or(Path::new("."))).with_context(what)?;
        if self.all.len() > KEEP + KEEP / 10 {
            self.all.drain(..self.all.len() - KEEP);
            let text = self.all.iter().map(serde_json::to_string).collect::<Result<Vec<_>, _>>()?.join("\n") + "\n";
            let tmp = self.path.with_extension("tmp");
            std::fs::write(&tmp, text).with_context(what)?;
            return std::fs::rename(tmp, &self.path).with_context(what);
        }
        let mut f = std::fs::File::options().create(true).append(true).open(&self.path).with_context(what)?;
        Ok(writeln!(f, "{line}")?)
    }
    /// Frühere Messungen unter denselben Umständen, die jüngste zuletzt
    pub fn before(&self, e: &Entry) -> Vec<&Entry> {
        self.all.iter().filter(|o| o.same(e) && o.when < e.when).collect()
    }
    /// Üblicher Wert: der mittlere der letzten Messungen. `None`, solange es zu wenige sind
    pub fn usual(&self, e: &Entry, key: &str) -> Option<f32> {
        let old = self.before(e);
        let mut v: Vec<f32> = old.iter().rev().filter_map(|o| o.got.values.get(key).copied()).take(LOOK).collect();
        v.sort_by(f32::total_cmp);
        (v.len() >= 3).then(|| v[v.len() / 2])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(when: u64, scene: &str, step: f32) -> Entry {
        let values = [("step_ms".to_string(), step)].into();
        Entry { when, scene: scene.into(), got: Measured { values, ..Default::default() }, ..Default::default() }
    }
    #[test]
    fn survives_a_restart_and_knows_what_is_usual() {
        let p = std::env::temp_dir().join(format!("skald_history_{}/a.jsonl", std::process::id()));
        let mut h = History::open(&p);
        for (k, ms) in [2.0, 9.0, 2.2, 2.1].into_iter().enumerate() {
            h.add(at(k as u64, "klamm", ms)).unwrap();
        }
        h.add(at(9, "hoehle", 50.0)).unwrap();
        let h = History::open(&p);
        assert_eq!(h.all.len(), 5);
        assert_eq!(h.usual(&at(10, "klamm", 0.0), "step_ms"), Some(2.2));
        assert_eq!(h.usual(&at(10, "hoehle", 0.0), "step_ms"), None);
        std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
    }
}

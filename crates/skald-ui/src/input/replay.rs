//! Aufzeichnungen: alle Eingaben eines Laufs, als Textdatei gespeichert und gelesen.
use super::{Actions, Input, line};
use crate::settings::Saved;
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value};
use std::{path::Path, sync::Arc};

/// Aufzeichnung. Datei: Kopfzeile, dann eine Zeile je Änderung: `Anzahl dt mx my lx ly Aktionen`.
/// Dazwischen `store {…}` für den Spielstand, `settings {…}` für die Einstellungen beim Start und `eval "…"` für Luau vor
/// dem nächsten Bild, alles als JSON.
#[derive(Clone, Default)]
pub struct Replay {
    pub seed: u64,
    pub scene: String,
    /// Spielstand beim Start, damit ein Nachspielen gleich beginnt
    pub store: Map<String, Value>,
    /// Im Dev-Modus eingespielter Luau-Text: vor welchem Bild, welcher Text
    pub evals: Vec<(usize, String)>,
    pub frames: Vec<Input>,
    /// Einstellungen beim Start, soweit sie von der Vorgabe abweichen
    pub settings: Saved,
    pub actions: Arc<Actions>,
}
impl Replay {
    /// Anfang der Datei: Zufall, Szene, Spielstand und Einstellungen
    pub fn head(&self) -> String {
        let mut s = format!("skald-replay 1 {} {}\n", self.seed, self.scene);
        if !self.store.is_empty() {
            s += &format!("store {}\n", json(&self.store));
        }
        if !self.settings.is_empty() {
            s += &format!("settings {}\n", json(&self.settings));
        }
        s
    }
    /// Die Zeilen der Bilder `from..to` mit allem, was davor eingespielt wurde. Aneinandergehängt ergeben Stücke das
    /// Ganze.
    pub fn lines(&self, from: usize, to: usize) -> String {
        let (mut s, mut i) = (String::new(), from);
        let to = to.min(self.frames.len());
        while i < to {
            self.evals.iter().filter(|e| e.0 == i).for_each(|e| s += &format!("eval {}\n", json(&e.1)));
            // Gleiche Bilder bis zum nächsten eval in einer Zeile
            let f = &self.frames[i];
            let end = self.evals.iter().map(|e| e.0).filter(|k| *k > i).min().unwrap_or(usize::MAX).min(to);
            // Eine Eingabe, die keine Zahl ist, gleicht nicht einmal sich selbst
            let n = self.frames[i..end].iter().take_while(|g| *g == f).count().max(1);
            s += &format!("{n} {}\n", line::write(f, &self.actions));
            i += n;
        }
        s
    }
    pub fn save(&self, p: &Path) -> Result<()> {
        let mut s = self.head() + &self.lines(0, self.frames.len());
        // Nach dem letzten Bild eingespielt
        let last = self.evals.iter().filter(|e| e.0 >= self.frames.len());
        last.for_each(|e| s += &format!("eval {}\n", json(&e.1)));
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        Ok(std::fs::write(p, s)?)
    }
    pub fn load(p: &Path, actions: &Arc<Actions>) -> Result<Self> {
        let t = std::fs::read_to_string(p).with_context(|| format!("{} is missing", p.display()))?;
        let mut l = t.lines();
        let h: Vec<_> = l.next().unwrap_or("").splitn(4, ' ').collect();
        ensure!(h.len() == 4 && h[0] == "skald-replay", "{}: not a recording", p.display());
        let mut r = Self { seed: h[2].parse()?, scene: h[3].into(), actions: actions.clone(), ..Default::default() };
        for (k, l) in l.enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            let at = format!("{}:{}", p.display(), k + 2);
            if let Some(j) = l.strip_prefix("store ") {
                r.store = serde_json::from_str(j).with_context(|| format!("{at}: invalid JSON"))?;
            } else if let Some(j) = l.strip_prefix("settings ") {
                r.settings = serde_json::from_str(j).with_context(|| format!("{at}: invalid JSON"))?;
            } else if let Some(j) = l.strip_prefix("eval ") {
                let code = serde_json::from_str(j).with_context(|| format!("{at}: invalid JSON"))?;
                r.evals.push((r.frames.len(), code));
            } else {
                let (n, i) = line::read(l, actions, &at)?;
                r.frames.extend(std::iter::repeat_n(i, n));
            }
        }
        Ok(r)
    }
}
/// Text, Spielstand und Einstellungen lassen sich immer als JSON schreiben
fn json(v: &impl serde::Serialize) -> String {
    serde_json::to_string(v).unwrap_or_default()
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::CellRead;
    use glam::Vec2;
    #[test]
    fn replay_round_trip() {
        let mut a = Input { dt: 0.016666668, mv: Vec2::new(0.3, -1.0), ..Default::default() };
        a.set("dodge");
        let actions = Arc::new(Actions::builtin());
        let b =
            Input { at: Some(Vec2::new(3.5, 900.0)), wheel: -1.0, down: actions.bit("menu_ok").unwrap(), ..a.clone() };
        let c = Input { pull: [0.0, 0.25, 0.0, 0.0], dt: 0.1, pad: true, ..Default::default() };
        let cell = CellRead { step: "ripples".into(), cell: 7, value: [0.5, 0.0, -1.0, 1e-7] };
        let d = Input { dt: 0.1, cells: Some([cell].into()), ..Default::default() };
        let evals =
            vec![(0, "a = 1".into()), (1, "b = \"zwei\"\nc = 3".into()), (1, "d = 4".into()), (3, "e = 5".into())];
        let mut r = Replay {
            seed: 9,
            scene: "x".into(),
            evals,
            frames: vec![a.clone(), a, b, c, d],
            actions: actions.clone(),
            ..Default::default()
        };
        r.store.insert("gold".into(), 12.into());
        let p = std::env::temp_dir().join("skald_replay_test.txt");
        r.save(&p).unwrap();
        let b = Replay::load(&p, &actions).unwrap();
        assert_eq!((b.seed, b.scene, b.store, b.evals, b.frames), (r.seed, r.scene, r.store, r.evals, r.frames));
    }
    #[test]
    fn old_recordings_still_load() {
        let p = std::env::temp_dir().join("skald_replay_old.txt");
        std::fs::write(&p, "skald-replay 1 7 klamm\n30 0.016 0 1 0 0 \n2 0.016 0 1 0.5 0 pad attack walk\n").unwrap();
        let actions = Arc::new(Actions::builtin());
        let r = Replay::load(&p, &actions).unwrap();
        assert_eq!((r.frames.len(), r.frames[0].down, r.frames[31].pad), (32, 0, true));
        assert_eq!(r.frames[31].down, 1 | 1 << 15);
    }
}

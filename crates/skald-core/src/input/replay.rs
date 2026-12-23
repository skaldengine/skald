//! Aufzeichnungen: alle Eingaben eines Laufs, als Textdatei gespeichert und gelesen.
use super::{ACTIONS, Input};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use serde_json::{Map, Value};
use std::path::Path;

/// Aufzeichnung. Datei: Kopfzeile, dann eine Zeile je Änderung: `Anzahl dt mx my lx ly Aktionen`.
/// Dazwischen `store {…}` für den Spielstand beim Start und `eval "…"` für Luau vor dem nächsten Bild, beides als JSON.
#[derive(Clone, Default)]
pub struct Replay {
    pub seed: u64,
    pub scene: String,
    /// Spielstand beim Start, damit ein Nachspielen gleich beginnt
    pub store: Map<String, Value>,
    /// Im Dev-Modus eingespielter Luau-Text: vor welchem Bild, welcher Text
    pub evals: Vec<(usize, String)>,
    pub frames: Vec<Input>,
}
impl Replay {
    /// Anfang der Datei: Zufall, Szene und Spielstand
    pub fn head(&self) -> String {
        let store = if self.store.is_empty() { String::new() } else { format!("store {}\n", json(&self.store)) };
        format!("skald-replay 1 {} {}\n{store}", self.seed, self.scene)
    }
    /// Die Zeilen der Bilder `from..to` mit allem, was davor eingespielt wurde. Aneinandergehängt ergeben Stücke das
    /// Ganze.
    pub fn lines(&self, from: usize, to: usize) -> String {
        let (mut s, mut i) = (String::new(), from);
        let to = to.min(self.frames.len());
        while i < to {
            self.evals.iter().filter(|e| e.0 == i).for_each(|e| s += &format!("eval {}\n", json(&e.1)));
            // Gleiche Bilder bis zum nächsten eval in einer Zeile
            let f = self.frames[i];
            let end = self.evals.iter().map(|e| e.0).filter(|k| *k > i).min().unwrap_or(usize::MAX).min(to);
            let n = self.frames[i..end].iter().take_while(|g| **g == f).count();
            s += &format!("{n} {}\n", write_input(&f));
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
    pub fn load(p: &Path) -> Result<Self> {
        let t = std::fs::read_to_string(p).with_context(|| format!("{} is missing", p.display()))?;
        let mut l = t.lines();
        let h: Vec<_> = l.next().unwrap_or("").split(' ').collect();
        ensure!(h.len() == 4 && h[0] == "skald-replay", "{}: not a recording", p.display());
        let mut r = Self { seed: h[2].parse()?, scene: h[3].into(), ..Default::default() };
        for (k, l) in l.enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            let at = format!("{}:{}", p.display(), k + 2);
            if let Some(j) = l.strip_prefix("store ") {
                r.store = serde_json::from_str(j).with_context(|| format!("{at}: invalid JSON"))?;
            } else if let Some(j) = l.strip_prefix("eval ") {
                let code = serde_json::from_str(j).with_context(|| format!("{at}: invalid JSON"))?;
                r.evals.push((r.frames.len(), code));
            } else {
                let (n, i) = read_input(l, &at)?;
                r.frames.extend(std::iter::repeat_n(i, n));
            }
        }
        Ok(r)
    }
}
/// Text und Spielstand lassen sich immer als JSON schreiben
fn json(v: &impl serde::Serialize) -> String {
    serde_json::to_string(v).unwrap_or_default()
}
/// `dt mx my lx ly Aktionen`
fn write_input(f: &Input) -> String {
    let acts: Vec<_> = ACTIONS.iter().enumerate().filter(|(k, _)| f.down >> k & 1 != 0).map(|(_, a)| *a).collect();
    let pad = if f.pad { "pad " } else { "" };
    format!("{} {} {} {} {} {pad}{}", f.dt, f.mv.x, f.mv.y, f.look.x, f.look.y, acts.join(" "))
}
/// Anzahl der Bilder und ihre Eingabe. `at` nennt Datei und Zeile für Meldungen.
fn read_input(line: &str, at: &str) -> Result<(usize, Input)> {
    let w: Vec<_> = line.split_whitespace().collect();
    let f = |i: usize| -> Result<f32> {
        w.get(i).and_then(|x| x.parse().ok()).with_context(|| format!("{at}: expected a number"))
    };
    let mut a = Input { dt: f(1)?, mv: Vec2::new(f(2)?, f(3)?), look: Vec2::new(f(4)?, f(5)?), ..Default::default() };
    for x in &w[6..] {
        if *x == "pad" {
            a.pad = true;
        } else {
            a.down |= Input::action(x).with_context(|| format!("{at}: unknown action '{x}'. Allowed: {ACTIONS:?}"))?;
        }
    }
    Ok((f(0)? as usize, a))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay_round_trip() {
        let mut a = Input { dt: 0.016666668, mv: Vec2::new(0.3, -1.0), ..Default::default() };
        a.set("dodge");
        let evals =
            vec![(0, "a = 1".into()), (1, "b = \"zwei\"\nc = 3".into()), (1, "d = 4".into()), (3, "e = 5".into())];
        let mut r = Replay {
            seed: 9,
            scene: "x".into(),
            evals,
            frames: vec![a, a, Input { dt: 0.1, pad: true, ..Default::default() }],
            ..Default::default()
        };
        r.store.insert("gold".into(), 12.into());
        let p = std::env::temp_dir().join("skald_replay_test.txt");
        r.save(&p).unwrap();
        let b = Replay::load(&p).unwrap();
        assert_eq!((b.seed, b.scene, b.store, b.evals, b.frames), (r.seed, r.scene, r.store, r.evals, r.frames));
    }
}

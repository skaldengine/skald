//! Eingaben als Daten: aus Tastatur, Controller, Bot oder Aufzeichnung. Dadurch ist jeder Lauf wiederholbar.
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use std::path::Path;

pub const ACTIONS: [&str; 16] = [
    "attack", "heavy", "dodge", "jump", "lock", "use", "heal", "sprint", "pause", "skip", "block", "left", "right",
    "up", "down", "walk",
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Sekunden seit dem letzten Bild
    pub dt: f32,
    /// x = rechts, y = vorne
    pub mv: Vec2,
    /// Kameradrehung in Grad für dieses Bild
    pub look: Vec2,
    pub down: u16,
    /// Controller statt Tastatur
    pub pad: bool,
}
impl Input {
    pub fn action(name: &str) -> Option<u16> {
        ACTIONS.iter().position(|a| *a == name).map(|i| 1 << i)
    }
    pub fn set(&mut self, name: &str) {
        self.down |= Self::action(name).unwrap_or(0);
    }
}

/// Aufzeichnung. Datei: Kopfzeile, dann eine Zeile je Änderung: `Anzahl dt mx my lx ly Aktionen`.
/// Dazwischen `store {…}` für den Spielstand beim Start und `eval "…"` für Luau vor dem nächsten Bild, beides als JSON.
#[derive(Clone, Default)]
pub struct Replay {
    pub seed: u64,
    pub scene: String,
    /// Spielstand beim Start, damit ein Nachspielen gleich beginnt
    pub store: serde_json::Map<String, serde_json::Value>,
    /// Im Dev-Modus eingespielter Luau-Text: vor welchem Bild, welcher Text
    pub evals: Vec<(usize, String)>,
    pub frames: Vec<Input>,
}
impl Replay {
    pub fn save(&self, p: &Path) -> Result<()> {
        let mut s = format!("skald-replay 1 {} {}\n", self.seed, self.scene);
        if !self.store.is_empty() {
            s += &format!("store {}\n", serde_json::to_string(&self.store)?);
        }
        let mut i = 0;
        loop {
            for (_, code) in self.evals.iter().filter(|e| e.0 == i) {
                s += &format!("eval {}\n", serde_json::to_string(code)?);
            }
            let Some(&f) = self.frames.get(i) else { break };
            let end =
                self.evals.iter().map(|e| e.0).filter(|k| *k > i).min().unwrap_or(usize::MAX).min(self.frames.len());
            let n = self.frames[i..end].iter().take_while(|g| **g == f).count();
            let acts: Vec<_> =
                ACTIONS.iter().enumerate().filter(|(k, _)| f.down >> k & 1 != 0).map(|(_, a)| *a).collect();
            s += &format!(
                "{n} {} {} {} {} {} {}{}\n",
                f.dt,
                f.mv.x,
                f.mv.y,
                f.look.x,
                f.look.y,
                if f.pad { "pad " } else { "" },
                acts.join(" ")
            );
            i += n;
        }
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
            let bad = || format!("{}:{}: invalid JSON", p.display(), k + 2);
            if let Some(j) = l.strip_prefix("store ") {
                r.store = serde_json::from_str(j).with_context(bad)?;
                continue;
            }
            if let Some(j) = l.strip_prefix("eval ") {
                r.evals.push((r.frames.len(), serde_json::from_str(j).with_context(bad)?));
                continue;
            }
            let w: Vec<_> = l.split_whitespace().collect();
            let f = |i: usize| -> Result<f32> {
                w.get(i)
                    .and_then(|x| x.parse().ok())
                    .with_context(|| format!("{}:{}: expected a number", p.display(), k + 2))
            };
            let mut a =
                Input { dt: f(1)?, mv: Vec2::new(f(2)?, f(3)?), look: Vec2::new(f(4)?, f(5)?), ..Default::default() };
            for x in &w[6..] {
                if *x == "pad" {
                    a.pad = true;
                } else {
                    a.down |= Input::action(x).with_context(|| {
                        format!("{}:{}: unknown action '{x}'. Allowed: {ACTIONS:?}", p.display(), k + 2)
                    })?;
                }
            }
            r.frames.extend(std::iter::repeat_n(a, f(0)? as usize));
        }
        Ok(r)
    }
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

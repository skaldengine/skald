//! Eingaben als Daten: aus Tastatur, Controller, Bot oder Aufzeichnung. Dadurch ist jeder Lauf wiederholbar.
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use std::path::Path;

pub const ACTIONS: [&str; 16] = ["attack", "heavy", "dodge", "jump", "lock", "use", "heal", "sprint", "pause", "skip", "block", "left", "right", "up", "down", "walk"];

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
#[derive(Clone, Default)]
pub struct Replay {
    pub seed: u64,
    pub scene: String,
    pub frames: Vec<Input>,
}
impl Replay {
    pub fn save(&self, p: &Path) -> Result<()> {
        let mut s = format!("skald-replay 1 {} {}\n", self.seed, self.scene);
        let mut i = 0;
        while i < self.frames.len() {
            let f = self.frames[i];
            let n = self.frames[i..].iter().take_while(|g| **g == f).count();
            let acts: Vec<_> = ACTIONS.iter().enumerate().filter(|(k, _)| f.down >> k & 1 != 0).map(|(_, a)| *a).collect();
            s += &format!("{n} {} {} {} {} {} {}{}\n", f.dt, f.mv.x, f.mv.y, f.look.x, f.look.y, if f.pad { "pad " } else { "" }, acts.join(" "));
            i += n;
        }
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        Ok(std::fs::write(p, s)?)
    }
    pub fn load(p: &Path) -> Result<Self> {
        let t = std::fs::read_to_string(p).with_context(|| format!("{} fehlt", p.display()))?;
        let mut l = t.lines();
        let h: Vec<_> = l.next().unwrap_or("").split(' ').collect();
        ensure!(h.len() == 4 && h[0] == "skald-replay", "{}: keine Aufzeichnung", p.display());
        let mut frames = vec![];
        for (k, l) in l.enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            let w: Vec<_> = l.split_whitespace().collect();
            let f = |i: usize| -> Result<f32> { w.get(i).and_then(|x| x.parse().ok()).with_context(|| format!("{}:{}: Zahl erwartet", p.display(), k + 2)) };
            let mut a = Input { dt: f(1)?, mv: Vec2::new(f(2)?, f(3)?), look: Vec2::new(f(4)?, f(5)?), ..Default::default() };
            for x in &w[6..] {
                if *x == "pad" {
                    a.pad = true;
                } else {
                    a.down |= Input::action(x).with_context(|| format!("{}:{}: unbekannte Aktion '{x}'. Erlaubt: {ACTIONS:?}", p.display(), k + 2))?;
                }
            }
            frames.extend(std::iter::repeat_n(a, f(0)? as usize));
        }
        Ok(Self { seed: h[2].parse()?, scene: h[3].into(), frames })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay_round_trip() {
        let mut a = Input { dt: 0.016666668, mv: Vec2::new(0.3, -1.0), ..Default::default() };
        a.set("dodge");
        let r = Replay { seed: 7, scene: "x".into(), frames: vec![a, a, Input { dt: 0.1, pad: true, ..Default::default() }] };
        let p = std::env::temp_dir().join("skald_replay_test.txt");
        r.save(&p).unwrap();
        assert_eq!(Replay::load(&p).unwrap().frames, r.frames);
    }
}

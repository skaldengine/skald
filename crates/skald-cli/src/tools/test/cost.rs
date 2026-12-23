//! Was die Schritte eines Testspielers kosten, je Szene, und ob das noch in den Grenzen liegt.
use crate::perf::{self, sentences};
use skald_work::{Clock, Measured, Part, Table, Tally};
use std::path::Path;

/// Nach einem Szenenwechsel füllen sich erst Listen und Zwischenspeicher
const SETTLE: u32 = 30;
/// Unter so vielen Schritten sagt eine Messung nichts
const ENOUGH: usize = 120;

#[derive(Default)]
pub struct Cost {
    scenes: Vec<(String, Tally)>,
    settle: u32,
    now: String,
    parts: Vec<Part>,
}
/// Eine Szene mit ihren Messwerten
pub struct Spent {
    pub scene: String,
    pub steps: usize,
    pub got: Measured,
}
impl Cost {
    /// Einen Schritt messen. Gezählt wird die Rechenzeit dieses Threads, daneben laufen andere
    pub fn step<R>(&mut self, scene: &str, f: impl FnOnce() -> R) -> R {
        // Der letzte Schritt zählt erst jetzt: Wechselte er die Szene, steckt ihr ganzes Laden darin
        if self.now == scene {
            self.keep(scene);
        } else {
            (self.now, self.settle) = (scene.into(), SETTLE);
        }
        skald_work::begin(Clock::Cpu);
        let r = f();
        skald_work::end_into(&mut self.parts);
        r
    }
    fn keep(&mut self, scene: &str) {
        if self.settle > 0 {
            self.settle -= 1;
            return;
        }
        let k = self.scenes.iter().position(|s| s.0 == scene).unwrap_or_else(|| {
            self.scenes.push((scene.into(), Tally::default()));
            self.scenes.len() - 1
        });
        self.scenes[k].1.add(&self.parts);
    }
    pub fn spent(self) -> Vec<Spent> {
        let enough = self.scenes.into_iter().filter(|s| s.1.frames() >= ENOUGH);
        enough.map(|(scene, t)| Spent { scene, steps: t.frames(), got: t.measured("step") }).collect()
    }
}
/// Was zu teuer war, mit der Szene davor
pub fn too_much(table: &Table, spent: &[Spent]) -> Vec<String> {
    let one = |s: &Spent| {
        let bad = sentences(&table.over(&s.scene, &s.got), &s.got);
        bad.into_iter().map(|b| format!("{}: {b}", s.scene)).collect::<Vec<_>>()
    };
    spent.iter().flat_map(one).collect()
}
/// In den Verlauf schreiben. Ob das gelingt, entscheidet nicht über den Test
pub fn remember<'a>(root: &Path, game: &str, all: impl Iterator<Item = (&'a str, &'a [Spent])>) {
    let mut h = perf::history(root, game);
    for (bot, spent) in all {
        for s in spent {
            if let Err(e) = h.add(perf::entry(root, "test", &s.scene, bot.into(), s.got.clone())) {
                log::warn!("The history of measurements was not written: {e:#}");
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_scene_counts_once_it_has_settled() {
        let mut c = Cost::default();
        for k in 0..400 {
            c.step(if k < 200 { "a" } else { "b" }, || {
                skald_work::part!("physics");
            });
        }
        for _ in 0..100 {
            c.step("short", || ());
        }
        let s = c.spent();
        assert_eq!(s.iter().map(|s| (s.scene.as_str(), s.steps)).collect::<Vec<_>>(), [("a", 169), ("b", 169)]);
        assert!(s[0].got.parts.contains_key("physics"));
        let table = Table::parse("[scene.a]\nstep_ms = 0.0").unwrap();
        let bad = too_much(&table, &s);
        assert!(bad.len() == 1 && bad[0].starts_with("a: step_ms is"), "{bad:?}");
    }
}

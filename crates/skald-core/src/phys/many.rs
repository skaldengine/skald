//! Auf wie vielen Kernen gerechnet wird. Die Löser von rapier warten in Schleifen aufeinander: Mit allen Kernen
//! steht das Bild, sobald ein anderes Programm einen davon braucht. Drei genügen auch für Tausende Körper.
use super::Phys;
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::sync::{Arc, OnceLock};

/// Ab so vielen wachen Körpern lohnen sich mehrere Kerne. Tausend kosten einen Kern 1 ms
const CROWD: usize = 500;
/// So schnell ist es immer gut genug, ms
const FAST: f32 = 2.0;
/// Was ein Körper einen Kern höchstens kostet, solange niemand gemessen hat, ms
const GUESS: f32 = 4e-3;
/// So viele Schritte rechnet einer allein, wenn sich mehrere behindern: beim ersten Mal und höchstens
const REST: (u32, u32) = (60, 2400);
/// Nach so vielen guten Schritten ist die Störung vorbei
const GOOD: u32 = 240;

type Pool = Option<Arc<ThreadPool>>;
fn pool(threads: usize) -> Pool {
    let name = |k| format!("physik {k}");
    ThreadPoolBuilder::new().num_threads(threads).thread_name(name).build().map(Arc::new).ok()
}
/// Einer für wenige, einer für viele Körper. Alle Welten teilen sie sich.
fn pools() -> &'static [Pool; 2] {
    static POOLS: OnceLock<[Pool; 2]> = OnceLock::new();
    POOLS.get_or_init(|| {
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        [pool(1), pool((cores / 2).clamp(1, 3))]
    })
}

/// Für eine Welt mit einem einzigen Körper
pub(super) fn alone() -> Pool {
    pools()[0].clone()
}
/// Merkt, wenn sich die Kerne gegenseitig aufhalten, weil der Rechner anderes zu tun hat: Dann ist einer allein bis zu
/// hundertmal schneller. Das hängt von der Uhr ab, das Ergebnis der Rechnung aber nicht von der Zahl der Kerne
#[derive(Default)]
pub(super) struct Pace {
    /// So viele Schritte noch allein
    rest: u32,
    /// So lange war es beim letzten Mal
    last: u32,
    /// ms je Körper auf einem Kern, 0 = noch nie gemessen
    one: f32,
    /// So viele gute Schritte mit mehreren Kernen hintereinander
    good: u32,
}
impl Pace {
    fn many(&self, awake: usize) -> bool {
        awake > CROWD && self.rest == 0
    }
    /// Ein Schritt mit so vielen wachen Körpern dauerte `ms`
    pub fn feel(&mut self, awake: usize, ms: f32) {
        if awake <= CROWD {
            return;
        }
        let each = ms / awake as f32;
        if self.rest > 0 {
            self.rest -= 1;
            // Auch einer allein wird gestört. Es zählt, was er in guten Augenblicken schafft
            self.one = if self.one == 0.0 { each } else { each.min(self.one + (each - self.one) * 0.05) };
            return;
        }
        let most = if self.one == 0.0 { GUESS } else { self.one * 1.5 };
        if ms < FAST || each < most {
            self.good += 1;
            if self.good > GOOD {
                self.last = 0;
            }
            return;
        }
        // Auch wenn es nur ein Ausreißer war, kostet eine Pause fast nichts
        self.last = (self.last * 2).clamp(REST.0, REST.1);
        (self.rest, self.good) = (self.last, 0);
    }
}
impl Phys {
    /// Vor jedem Schritt. Das Ergebnis hängt nicht davon ab, der Test `threads` in `tests/physik` prüft es. Gibt
    /// zurück, wie viele Körper wach sind.
    pub(super) fn share_out(&mut self) -> usize {
        let awake = self.w.islands.active_bodies().count();
        if self.threads == 0 {
            self.w.set_thread_pool(pools()[self.pace.many(awake) as usize].clone());
        } else if self.w.num_threads() != Some(self.threads) {
            self.w.set_thread_pool(pool(self.threads));
        }
        awake
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Schritte, die von `n` mit mehreren Kernen gerechnet wurden, wenn sie `many` und `one` ms brauchen
    fn shared(p: &mut Pace, n: usize, many: f32, one: f32) -> usize {
        let step = |p: &mut Pace| {
            let m = p.many(2000);
            p.feel(2000, if m { many } else { one });
            m
        };
        (0..n).filter(|_| step(p)).count()
    }
    #[test]
    fn cores_that_hinder_each_other_are_left_out() {
        let mut p = Pace::default();
        assert!(!p.many(CROWD) && p.many(CROWD + 1));
        assert_eq!(shared(&mut p, 1000, 1.5, 2.6), 1000);
        // Ein anderes Programm braucht den Rechner: Wer es wieder versucht, wartet jedes Mal länger
        let tried = shared(&mut p, 5000, 250.0, 3.5);
        assert!(tried < 10, "{tried} slow steps");
        // Danach geht es nach der letzten Pause wieder mit allen
        shared(&mut p, REST.1 as usize, 1.5, 2.6);
        assert_eq!(shared(&mut p, GOOD as usize + 1, 1.5, 2.6), GOOD as usize + 1);
        assert_eq!(p.last, 0);
    }
}

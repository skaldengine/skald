//! Auf wie vielen Kernen gerechnet wird. Die Löser von rapier warten in Schleifen aufeinander: Mit allen Kernen
//! steht das Bild, sobald ein anderes Programm einen davon braucht. Drei genügen auch für tausend Körper.
use super::Phys;
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::sync::{Arc, OnceLock};

/// Ab so vielen wachen Körpern lohnen sich mehrere Kerne
const CROWD: usize = 160;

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

impl Phys {
    /// Vor jedem Schritt. Das Ergebnis hängt nicht davon ab, der Test `threads` in `tests/physik` prüft es.
    pub(super) fn share_out(&mut self) {
        if self.threads > 0 {
            if self.w.num_threads() != Some(self.threads) {
                self.w.set_thread_pool(pool(self.threads));
            }
            return;
        }
        let many = self.w.islands.active_bodies().count() > CROWD;
        self.w.set_thread_pool(pools()[many as usize].clone());
    }
}

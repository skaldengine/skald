//! Mehrere Spiele gleichzeitig, jedes auf einem eigenen Faden.
//!
//! Nicht mit rayon: Ein Spiel wartet beim Szenenwechsel auf seinen Lader, und der rechnet mit rayon. Belegen die Spiele
//! alle Fäden von rayon, wartet jeder auf jeden, für immer.
use std::{
    num::NonZero,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

/// So viele zugleich, wenn niemand etwas anderes sagt. Ein Spiel mit großer Szene braucht 2 bis 3 GB
pub fn usual() -> usize {
    thread::available_parallelism().map_or(2, NonZero::get).div_ceil(4).clamp(1, 6)
}
/// `f` für jeden Eintrag, höchstens `jobs` zugleich. Die Ergebnisse stehen in der Reihenfolge der Einträge.
pub fn each<T: Sync, R: Send>(all: &[T], jobs: usize, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::with_capacity(all.len())));
    thread::scope(|s| {
        for _ in 0..jobs.clamp(1, all.len().max(1)) {
            // Skripte dürfen tief rekursiv sein, dafür reichen die üblichen 2 MB nicht
            let work = || {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(x) = all.get(i) else { break };
                    let r = f(x);
                    out.lock().unwrap().push((i, r));
                }
            };
            thread::Builder::new().stack_size(8 << 20).spawn_scoped(s, work).expect("a thread for a game");
        }
    });
    let mut v = out.into_inner().unwrap();
    v.sort_by_key(|(i, _)| *i);
    v.into_iter().map(|(_, r)| r).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_the_order_and_does_everything_once() {
        let v: Vec<u32> = (0..100).collect();
        assert_eq!(each(&v, 7, |x| x * 2), (0..100).map(|x| x * 2).collect::<Vec<_>>());
        assert!(each(&[] as &[u32], 3, |x| *x).is_empty());
    }
    /// Der Fall, der früher hängen blieb: alle warten auf Fäden, die selbst mit rayon rechnen
    #[test]
    fn games_may_wait_for_loaders_that_use_rayon() {
        use rayon::prelude::*;
        let load = |n: &u64| {
            let n = *n;
            thread::spawn(move || (0..n).into_par_iter().sum::<u64>()).join().unwrap()
        };
        let v = vec![1000; 4 * rayon::current_num_threads()];
        assert!(each(&v, v.len(), load).iter().all(|s| *s == 499_500));
    }
}

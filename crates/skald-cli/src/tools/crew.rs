//! Mehrere Spiele nebeneinander, jedes auf einem eigenen Faden, und nur so viele, wie der Speicher des Rechners verträgt.
//!
//! Nicht mit rayon: Ein Spiel wartet beim Szenenwechsel auf seinen Lader, und der rechnet mit rayon. Belegen die Spiele
//! alle Fäden von rayon, wartet jeder auf jeden, für immer.
use std::{
    sync::{Condvar, Mutex, MutexGuard, PoisonError, atomic::AtomicUsize, atomic::Ordering::Relaxed},
    thread::{Builder, scope},
    time::Duration,
};

/// So viel bleibt für alles andere auf dem Rechner frei
const REST: u64 = 2 << 30;
/// Vermutung für den Bedarf eines Spiels, bevor eins geladen ist
const GUESS: u64 = 1200 << 20;
/// Tiefe Skripte und große Szenen brauchen mehr als die üblichen 2 MB
const STACK: usize = 8 << 20;

/// So viele zugleich, wenn niemand etwas anderes sagt: für jeden Kern eins. Weniger werden es durch den Speicher
pub fn usual() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get())
}

#[derive(Default)]
struct State {
    running: usize,
    /// Davon noch beim Laden: Was sie brauchen, fehlt im freien Speicher noch nicht
    loading: usize,
    /// Der größte Bedarf, den ein geladenes Spiel hatte
    need: u64,
}
pub struct Crew {
    state: Mutex<State>,
    changed: Condvar,
    /// Was das Programm ohne ein einziges Spiel braucht
    base: u64,
}
/// Platz für ein Spiel, bis zum Ende dieses Werts
pub struct Seat<'a> {
    crew: &'a Crew,
    loading: bool,
}
/// Passt noch eins neben die laufenden?
fn fits(s: &State, free: u64) -> bool {
    let need = if s.need == 0 { GUESS } else { s.need };
    s.running == 0 || free > REST + need * (s.loading as u64 + 1)
}
impl Crew {
    fn new() -> Self {
        Self { state: Default::default(), changed: Condvar::new(), base: skald_work::ram().private }
    }
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
    fn sit(&self) -> Seat<'_> {
        let mut s = self.lock();
        while !fits(&s, skald_work::free()) {
            // Speicher kann auch ein fremdes Programm freigeben, davon erfährt hier niemand
            s = self.changed.wait_timeout(s, Duration::from_millis(500)).unwrap_or_else(PoisonError::into_inner).0;
        }
        s.running += 1;
        s.loading += 1;
        Seat { crew: self, loading: true }
    }
}
impl Seat<'_> {
    /// Das Spiel ist geladen, ab jetzt steht fest, was es braucht
    pub fn loaded(&mut self) {
        if !std::mem::replace(&mut self.loading, false) {
            return;
        }
        let mut s = self.crew.lock();
        let used = skald_work::ram().private.saturating_sub(self.crew.base);
        s.need = s.need.max(used / s.running.max(1) as u64);
        s.loading -= 1;
        drop(s);
        self.crew.changed.notify_all();
    }
}
impl Drop for Seat<'_> {
    fn drop(&mut self) {
        self.loaded();
        self.crew.lock().running -= 1;
        self.crew.changed.notify_all();
    }
}
/// `f` für jedes Ding, höchstens `jobs` gleichzeitig. Ergebnisse in der alten Reihenfolge
pub fn all<T: Sync, R: Send>(things: &[T], jobs: usize, f: impl Fn(&T, &mut Seat) -> R + Sync) -> Vec<R> {
    let (crew, next) = (Crew::new(), AtomicUsize::new(0));
    let done: Vec<Mutex<Option<R>>> = things.iter().map(|_| Mutex::new(None)).collect();
    let work = || {
        skald_work::serial(true);
        while let Some((t, out)) = Some(next.fetch_add(1, Relaxed)).and_then(|k| Some((things.get(k)?, &done[k]))) {
            let r = f(t, &mut crew.sit());
            *out.lock().unwrap_or_else(PoisonError::into_inner) = Some(r);
        }
    };
    scope(|s| {
        for k in 0..jobs.clamp(1, things.len().max(1)) {
            let b = Builder::new().name(format!("bot {k}")).stack_size(STACK);
            b.spawn_scoped(s, work).expect("threads can be started");
        }
    });
    done.into_iter().filter_map(|d| d.into_inner().unwrap_or_else(PoisonError::into_inner)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order_stays_and_nobody_is_forgotten() {
        let v: Vec<u32> = (0..40).collect();
        let r = all(&v, 6, |x, seat| {
            seat.loaded();
            x * 2
        });
        assert_eq!(r, v.iter().map(|x| x * 2).collect::<Vec<_>>());
    }
    /// Der Fall, der früher hängen blieb: alle warten auf Fäden, die selbst mit rayon rechnen
    #[test]
    fn games_may_wait_for_loaders_that_use_rayon() {
        use rayon::prelude::*;
        let load = |n: &u64, _: &mut Seat| {
            let n = *n;
            std::thread::spawn(move || (0..n).into_par_iter().sum::<u64>()).join().unwrap()
        };
        let v = vec![1000; 4 * rayon::current_num_threads()];
        assert!(all(&v, v.len(), load).iter().all(|s| *s == 499_500));
    }
    #[test]
    fn a_full_computer_runs_one_after_the_other() {
        let gb = 1 << 30;
        let s = |running, loading, need| State { running, loading, need };
        assert!(fits(&s(0, 0, 0), 0), "one always runs");
        assert!(!fits(&s(1, 1, 0), 4 * gb));
        assert!(fits(&s(1, 0, 3 * gb), 6 * gb));
        assert!(!fits(&s(2, 1, 3 * gb), 6 * gb), "one still loads and will need its part");
    }
}

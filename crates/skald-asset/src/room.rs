//! Platz im Arbeitsspeicher für das Aufbereiten. Ein großes Bild braucht dabei zehnmal so viel wie fertig, und auf acht
//! Threads zugleich waren das 10 GB. Wer viel braucht, wartet hier, bis andere fertig sind.
use anyhow::Result;
use std::{
    panic::resume_unwind,
    sync::{
        Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
    thread::{available_parallelism, scope},
};

/// So viel belegt das Aufbereiten zusammen. Was allein schon mehr braucht, läuft allein
const LIMIT: u64 = 2500 << 20;

static USED: Mutex<u64> = Mutex::new(0);
static LESS: Condvar = Condvar::new();

fn used() -> MutexGuard<'static, u64> {
    USED.lock().unwrap_or_else(PoisonError::into_inner)
}
/// Gibt den Platz am Ende zurück, auch nach einem Fehler
pub struct Room(u64);
impl Drop for Room {
    fn drop(&mut self) {
        *used() -= self.0;
        LESS.notify_all();
    }
}
/// Warten, bis so viele Bytes frei sind
pub fn room(bytes: u64) -> Room {
    let full = |u: &mut u64| *u > 0 && *u + bytes > LIMIT;
    let mut u = LESS.wait_while(used(), full).unwrap_or_else(PoisonError::into_inner);
    *u += bytes;
    Room(bytes)
}
/// Mehrere große Dinge zugleich aufbereiten, jedes auf einem eigenen Faden. Nicht mit rayon: Wer dort Platz hält und auf
/// seine eigenen Teile wartet, bekommt vom Verteiler das nächste große Ding, und das wartet auf ebendiesen Platz, für
/// immer. Rechnen dürfen die einzelnen Dinge weiter mit rayon
pub fn apart<T: Sync, R: Send>(all: &[T], f: impl Fn(&T) -> Result<R> + Sync) -> Result<Vec<R>> {
    let n = available_parallelism().map_or(1, |n| n.get()).min(all.len());
    if n <= 1 {
        return all.iter().map(f).collect();
    }
    let next = AtomicUsize::new(0);
    let work = || {
        let mut out = vec![];
        while let Some((k, x)) = Some(next.fetch_add(1, Relaxed)).and_then(|k| Some((k, all.get(k)?))) {
            let r = f(x);
            if r.is_err() {
                next.store(all.len(), Relaxed);
            }
            out.push((k, r));
        }
        out
    };
    let mut done: Vec<_> = scope(|s| {
        let hands: Vec<_> = (0..n).map(|_| s.spawn(work)).collect();
        hands.into_iter().flat_map(|h| h.join().unwrap_or_else(|p| resume_unwind(p))).collect()
    });
    done.sort_unstable_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rayon::prelude::*;
    use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
    #[test]
    fn many_large_things_with_inner_work_finish_in_order() {
        let all: Vec<u64> = (0..200).collect();
        let one = |k: &u64| {
            let _r = room(LIMIT / 2);
            assert!((0..20_000u64).into_par_iter().map(|x| x ^ k).max() > Some(0));
            Ok(*k)
        };
        assert_eq!(apart(&all, one).unwrap(), all);
        let bad = |k: &u64| if *k == 7 { anyhow::bail!("seven") } else { Ok(*k) };
        assert_eq!(apart(&all, bad).unwrap_err().to_string(), "seven");
    }
    #[test]
    fn never_more_than_allowed_and_never_stuck() {
        let (now, most) = (AtomicU64::new(0), AtomicU64::new(0));
        std::thread::scope(|s| {
            for k in 0..24u64 {
                let (now, most) = (&now, &most);
                // Der letzte ist größer als alles Erlaubte und kommt trotzdem dran
                let bytes = if k == 23 { LIMIT * 2 } else { LIMIT / 3 };
                s.spawn(move || {
                    let _r = room(bytes);
                    let sum = now.fetch_add(bytes, SeqCst) + bytes;
                    assert!(sum <= LIMIT || sum == bytes, "{sum}");
                    most.fetch_max(sum, SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    now.fetch_sub(bytes, SeqCst);
                });
            }
        });
        assert_eq!((now.load(SeqCst), most.load(SeqCst)), (0, LIMIT * 2));
    }
}

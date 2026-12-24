//! Platz im Arbeitsspeicher für das Aufbereiten. Ein großes Bild braucht dabei zehnmal so viel wie fertig, und auf acht
//! Threads zugleich waren das 10 GB. Wer viel braucht, wartet hier, bis andere fertig sind.
//!
//! Gerechnet wird auf eigenen Threads. Auf denen des Aufrufers ginge es nicht: Wer dort auf Teile seiner Arbeit wartet,
//! nimmt sich so lange die nächste vor, und die wartet dann auf den Platz, den er selbst belegt.
use anyhow::Result;
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::{
    cell::Cell,
    panic::resume_unwind,
    sync::{
        Condvar, Mutex, MutexGuard, OnceLock, PoisonError,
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
struct Room(u64);
impl Drop for Room {
    fn drop(&mut self) {
        *used() -= self.0;
        LESS.notify_all();
    }
}
/// Warten, bis so viele Bytes frei sind
fn room(bytes: u64) -> Room {
    let full = |u: &mut u64| *u > 0 && *u + bytes > LIMIT;
    let mut u = LESS.wait_while(used(), full).unwrap_or_else(PoisonError::into_inner);
    *u += bytes;
    Room(bytes)
}
/// Dieser Thread lässt anderen den Vortritt: Rechnen alle Kerne nebenher, wartet sonst das Bild auf einen davon
pub fn humble() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentThread() -> *mut std::ffi::c_void;
            fn SetThreadPriority(thread: *mut std::ffi::c_void, priority: i32) -> i32;
        }
        // Eine Stufe unter normal
        unsafe { SetThreadPriority(GetCurrentThread(), -1) };
    }
}
thread_local! {
    static QUIET: Cell<bool> = const { Cell::new(false) };
}
/// Was `f` auf diesem Thread mit [`with_room`] rechnet, nimmt mit `on` nur die halben Kerne und lässt dem Spiel den
/// Vortritt
pub fn quietly<T>(on: bool, f: impl FnOnce() -> T) -> T {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            QUIET.set(self.0);
        }
    }
    let _back = Back(QUIET.replace(on));
    f()
}
/// Threads zum Rechnen, einmal für alle Kerne und einmal für nebenher
fn hands(quiet: bool) -> Option<&'static ThreadPool> {
    static HANDS: [OnceLock<Option<ThreadPool>>; 2] = [const { OnceLock::new() }; 2];
    let build = || {
        let n = rayon::current_num_threads();
        let b = ThreadPoolBuilder::new();
        let b = if quiet {
            b.num_threads(n.div_ceil(2)).thread_name(|i| format!("cook aside {i}")).start_handler(|_| humble())
        } else {
            b.num_threads(n).thread_name(|i| format!("cook {i}"))
        };
        b.build().ok()
    };
    HANDS[quiet as usize].get_or_init(build).as_ref()
}
/// Rechnen, sobald so viele Bytes frei sind. `f` darf rayon benutzen, aber nicht selbst wieder um Platz bitten
pub fn with_room<T: Send>(bytes: u64, f: impl FnOnce() -> T + Send) -> T {
    let _room = room(bytes);
    let Some(hands) = hands(QUIET.get()) else { return f() };
    // Der Umweg über einen Thread, der nicht zu rayon gehört: Der Aufrufer schläft dann, statt sich Arbeit zu suchen
    scope(|s| s.spawn(|| hands.install(f)).join()).unwrap_or_else(|p| resume_unwind(p))
}
/// Mehrere große Dinge zugleich aufbereiten, jedes auf einem eigenen Thread, damit keiner von rayon darauf wartet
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
            let most = with_room(LIMIT / 2, || (0..20_000u64).into_par_iter().map(|x| x ^ k).max());
            assert!(most > Some(0));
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
    #[test]
    fn quiet_work_has_threads_of_its_own_and_ends_with_its_block() {
        let name = || with_room(1, || std::thread::current().name().unwrap_or_default().to_string());
        assert!(quietly(true, name).starts_with("cook aside "));
        assert!(!name().contains("aside"));
        assert!(!quietly(true, || quietly(false, name)).contains("aside"));
    }
    /// So bereitet das Spiel seine Modelle auf: viele zugleich, und jedes rechnet selbst wieder auf allen Kernen
    #[test]
    fn work_inside_of_work_does_not_wait_for_itself() {
        let (send, done) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let one = |k: u64| with_room(LIMIT / 2, || (0..4000u64).into_par_iter().map(|i| (i * k) % 7).sum::<u64>());
            send.send((0..200u64).into_par_iter().map(one).sum::<u64>()).ok();
        });
        assert!(done.recv_timeout(std::time::Duration::from_secs(60)).is_ok(), "stuck");
    }
}

//! Platz im Arbeitsspeicher für das Aufbereiten. Ein großes Bild braucht dabei zehnmal so viel wie fertig, und auf acht
//! Threads zugleich waren das 10 GB. Wer viel braucht, wartet hier, bis andere fertig sind.
//!
//! Gerechnet wird auf eigenen Threads. Auf denen des Aufrufers ginge es nicht: Wer dort auf Teile seiner Arbeit wartet,
//! nimmt sich so lange die nächste vor, und die wartet dann auf den Platz, den er selbst belegt.
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::panic::resume_unwind;
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, PoisonError};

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
/// Rechnen, sobald so viele Bytes frei sind. `f` darf rayon benutzen, aber nicht selbst wieder um Platz bitten
pub fn with_room<T: Send>(bytes: u64, f: impl FnOnce() -> T + Send) -> T {
    static HANDS: OnceLock<Option<ThreadPool>> = OnceLock::new();
    let n = rayon::current_num_threads();
    let build = || ThreadPoolBuilder::new().num_threads(n).thread_name(|i| format!("cook {i}")).build().ok();
    let _room = room(bytes);
    let Some(hands) = HANDS.get_or_init(build) else { return f() };
    // Der Umweg über einen Thread, der nicht zu rayon gehört: Der Aufrufer schläft dann, statt sich Arbeit zu suchen
    std::thread::scope(|s| s.spawn(|| hands.install(f)).join()).unwrap_or_else(|p| resume_unwind(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rayon::prelude::*;
    use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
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

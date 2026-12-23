//! Platz im Arbeitsspeicher für das Aufbereiten. Ein großes Bild braucht dabei zehnmal so viel wie fertig, und auf acht
//! Threads zugleich waren das 10 GB. Wer viel braucht, wartet hier, bis andere fertig sind.
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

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

#[cfg(test)]
mod tests {
    use super::*;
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
}

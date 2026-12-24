//! Wie viel früher als nötig ein Bild abgeschickt wird. Weckt das Betriebssystem zu spät, geht der Karte die Arbeit aus:
//! Dann kommt ein Bild doppelt so spät und das nächste gleich hinterher. Deshalb wächst der Vorsprung nach jedem Mal.
use super::SPARE;
use std::{
    sync::atomic::{AtomicU32, Ordering},
    time::{Duration, Instant},
};

/// So viel kommt je Mal dazu, und mehr wird es nie, in Mikrosekunden
const STEP: u32 = 1000;
const MOST: u32 = 8000;
/// So früh weckt es sich und zählt den Rest ab: Auf etwa eine halbe Millisekunde genau weckt das Betriebssystem
const AWAKE: Duration = Duration::from_micros(900);

#[derive(Default)]
pub struct Margin(AtomicU32);
impl Margin {
    pub fn now(&self) -> Duration {
        SPARE + Duration::from_micros(self.0.load(Ordering::Relaxed).into())
    }
    /// Die Karte wartete schon
    pub(super) fn late(&self) {
        self.0.store((self.0.load(Ordering::Relaxed) + STEP).min(MOST), Ordering::Relaxed);
    }
    /// Rechtzeitig: Langsam geht es zurück, nach etwa einer Sekunde auf die Hälfte
    pub(super) fn fine(&self) {
        self.0.store(self.0.load(Ordering::Relaxed) * 99 / 100, Ordering::Relaxed);
    }
}
/// Schlafen und pünktlich aufwachen
pub fn nap(time: Duration) {
    let end = Instant::now() + time;
    if let Some(t) = time.checked_sub(AWAKE) {
        std::thread::sleep(t);
    }
    while Instant::now() < end {
        std::hint::spin_loop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn who_is_late_gets_up_earlier_for_a_while() {
        let m = Margin::default();
        assert_eq!(m.now(), SPARE);
        (0..20).for_each(|_| m.late());
        assert_eq!(m.now(), SPARE + Duration::from_micros(MOST.into()));
        (0..70).for_each(|_| m.fine());
        assert!(m.now() < SPARE + Duration::from_micros(MOST as u64 * 11 / 20));
        (0..1000).for_each(|_| m.fine());
        assert_eq!(m.now(), SPARE);
    }
    #[test]
    fn a_nap_is_never_too_short() {
        for ms in [0, 1, 4] {
            let (t, d) = (Instant::now(), Duration::from_millis(ms));
            nap(d);
            assert!(t.elapsed() >= d);
        }
    }
}

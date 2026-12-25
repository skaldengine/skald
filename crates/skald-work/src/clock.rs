//! Zwei Uhren: die an der Wand und die, die nur läuft, solange dieser Thread wirklich rechnet. Mit der zweiten bleiben
//! Messungen auf einem vollen Rechner brauchbar.
use crate::Instant;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Clock {
    /// Wirkliche Zeit: was der Spieler merkt
    #[default]
    Wall,
    /// Rechenzeit dieses Threads: vergleichbar, auch wenn nebenher anderes läuft
    Cpu,
}
impl Clock {
    /// Nanosekunden seit irgendwann. Nur Unterschiede auf demselben Thread bedeuten etwas
    pub fn now(self) -> u64 {
        match self {
            Clock::Wall => wall(),
            Clock::Cpu => cpu(),
        }
    }
}
fn wall() -> u64 {
    static ZERO: OnceLock<Instant> = OnceLock::new();
    ZERO.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

#[cfg(windows)]
fn cpu() -> u64 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> isize;
        fn QueryThreadCycleTime(thread: isize, cycles: *mut u64) -> i32;
    }
    let read = || {
        let mut n = 0;
        // Schreibt eine Zahl in `n`, sonst nichts
        unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut n) };
        n
    };
    /// Takte je Nanosekunde. Gezählt wird im festen Takt der Zeituhr, nicht im wechselnden des Kerns
    static RATE: OnceLock<f64> = OnceLock::new();
    let rate = *RATE.get_or_init(|| {
        // Mehrere kurze Stücke, das schnellste zählt: In den anderen war der Thread nicht immer dran
        let one = |_| {
            let (t, a) = (Instant::now(), read());
            while t.elapsed().as_micros() < 400 {
                std::hint::spin_loop();
            }
            (read() - a) as f64 / t.elapsed().as_nanos() as f64
        };
        (0..12).map(one).fold(1e-3, f64::max)
    });
    (read() as f64 / rate) as u64
}
#[cfg(unix)]
fn cpu() -> u64 {
    // CLOCK_THREAD_CPUTIME_ID
    read(if cfg!(target_os = "macos") { 16 } else { 3 })
}
/// Rechenzeit aller Threads
#[cfg(unix)]
pub(crate) fn process() -> u64 {
    // CLOCK_PROCESS_CPUTIME_ID
    read(if cfg!(target_os = "macos") { 12 } else { 2 })
}
#[cfg(unix)]
fn read(which: i32) -> u64 {
    #[repr(C)]
    struct Time {
        s: i64,
        ns: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(which: i32, out: *mut Time) -> i32;
    }
    let mut t = Time { s: 0, ns: 0 };
    // Schreibt eine Zeit in `t`, sonst nichts
    unsafe { clock_gettime(which, &mut t) };
    t.s as u64 * 1_000_000_000 + t.ns as u64
}
#[cfg(not(any(windows, unix)))]
fn cpu() -> u64 {
    wall()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn sleeping_costs_nothing() {
        let work = |c: Clock| {
            let a = c.now();
            std::thread::sleep(Duration::from_millis(40));
            c.now() - a
        };
        assert!(work(Clock::Wall) >= 38_000_000);
        assert!(work(Clock::Cpu) < 15_000_000);
    }
    #[test]
    fn working_costs_about_its_time() {
        let (t, a) = (Instant::now(), Clock::Cpu.now());
        while t.elapsed() < Duration::from_millis(20) {
            std::hint::spin_loop();
        }
        let (ns, real) = (Clock::Cpu.now() - a, t.elapsed().as_nanos() as u64);
        // Nach unten großzügig: der Rechner darf voll sein
        assert!(ns > 500_000 && ns < real * 5 / 4, "{ns} of {real}");
    }
}

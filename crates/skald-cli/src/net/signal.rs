//! Strg+C, ein Dienst, der beendet wird, der Rechner fährt herunter: Der Server soll sich noch verabschieden und seine
//! Welt sichern.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ASKED: AtomicBool = AtomicBool::new(false);
static DONE: AtomicBool = AtomicBool::new(false);

/// Soll dieses Programm aufhören?
pub fn asked() -> bool {
    ASKED.load(Relaxed)
}
/// Alles ist gesichert
pub fn done() {
    DONE.store(true, Relaxed);
}
/// Von jetzt an beendet keines davon das Programm sofort
pub fn watch() {
    DONE.store(false, Relaxed);
    system::watch();
}
#[cfg(windows)]
mod system {
    use super::{ASKED, DONE, Relaxed};
    use std::time::Duration;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(f: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
    }
    /// Strg+C und Strg+Pause. Bei allem anderen endet das Programm, sobald diese Funktion zurückkehrt
    const KEYS: u32 = 1;
    unsafe extern "system" fn heard(what: u32) -> i32 {
        if ASKED.swap(true, Relaxed) && what <= KEYS {
            // Wer zweimal drückt, will nicht warten
            return 0;
        }
        let mut left = if what > KEYS { 450 } else { 0 };
        while left > 0 && !DONE.load(Relaxed) {
            std::thread::sleep(Duration::from_millis(10));
            left -= 1;
        }
        1
    }
    pub fn watch() {
        // Geht es nicht, endet das Programm wie jedes andere
        unsafe { SetConsoleCtrlHandler(Some(heard), 1) };
    }
}
#[cfg(unix)]
mod system {
    use super::{ASKED, Relaxed};

    unsafe extern "C" {
        fn signal(which: i32, f: extern "C" fn(i32)) -> usize;
    }
    /// Unterbrechen und beenden, auf Linux und macOS dieselben Nummern
    const ENDS: [i32; 2] = [2, 15];
    extern "C" fn heard(_: i32) {
        ASKED.store(true, Relaxed);
    }
    pub fn watch() {
        for s in ENDS {
            unsafe { signal(s, heard) };
        }
    }
}
#[cfg(not(any(windows, unix)))]
mod system {
    pub fn watch() {}
}

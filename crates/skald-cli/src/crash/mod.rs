//! Nach einem Absturz: ein Ordner mit dem Grund, den letzten Meldungen, der Aufzeichnung bis dahin und unter Windows
//! einem Speicherabbild. Nichts davon verlässt den Rechner von selbst.
//!
//! Die Aufzeichnung läuft immer mit (`trail.rs`), denn wer abstürzt, kann nichts mehr zusammensuchen.
#[cfg(windows)]
mod dump;
mod trail;

pub use trail::Trail;

use crate::logger;
use std::{
    path::{Path, PathBuf},
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::{SystemTime, UNIX_EPOCH},
};

/// So viele Ordner bleiben
const KEEP: usize = 10;
static DIR: OnceLock<PathBuf> = OnceLock::new();
/// Karte und Treiber, sobald sie bekannt sind
static CARD: Mutex<String> = Mutex::new(String::new());
static DONE: AtomicBool = AtomicBool::new(false);

/// Ab jetzt hinterlässt jeder Absturz einen Ordner in `dir`.
pub fn watch(dir: &Path) {
    if DIR.set(dir.into()).is_err() {
        return;
    }
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        usual(p);
        let trace = std::backtrace::Backtrace::force_capture();
        let who = std::thread::current().name().unwrap_or("unnamed").to_string();
        record(&format!("Thread '{who}': {p}\n\n{trace}"));
    }));
    #[cfg(windows)]
    dump::watch();
}
pub fn card(text: String) {
    if let Ok(mut c) = CARD.lock() {
        *c = text;
    }
}
/// Den Ordner anlegen, je Lauf nur einmal: Dem ersten Fehler folgen oft weitere.
pub fn record(why: &str) -> Option<PathBuf> {
    let root = DIR.get()?;
    if DONE.swap(true, Relaxed) {
        return None;
    }
    let dir = root.join(name(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())));
    std::fs::create_dir_all(&dir).ok()?;
    // `try_lock`: Der Absturz kann mitten in einer Meldung geschehen sein
    let card = CARD.try_lock().map(|c| c.clone()).unwrap_or_default();
    let text = format!("Skald {}\n{card}\n\n{why}\n\nLast messages\n{}", env!("CARGO_PKG_VERSION"), logger::last());
    std::fs::write(dir.join("crash.txt"), text).ok()?;
    if let Some(f) = trail::now(root) {
        std::fs::copy(f, dir.join("last.replay")).ok();
    }
    eprintln!("The crash was recorded in {}", dir.display());
    let old = folders(root);
    for p in old.iter().rev().skip(KEEP) {
        std::fs::remove_dir_all(p).ok();
    }
    Some(dir)
}
/// Ein Fehler, der das Spiel beendet hat. Nur was von der Karte kommt, zählt als Absturz
pub fn failed(e: &anyhow::Error) {
    let text = format!("{e:#}");
    // Der Satz mit „stopped working“ kommt aus `Gpu::told`, der mit „fit“ vom Anlegen von Puffern und Bildern
    let signs = [
        "DEVICE_LOST",
        "device has been lost",
        "graphics card stopped working",
        "OUT_OF_DEVICE_MEMORY",
        "device memory allocation has failed",
        "does not fit into memory",
    ];
    if signs.iter().any(|s| text.contains(s)) {
        record(&format!("The graphics card stopped answering: {text}"));
    }
}
/// Alle Ordner, der älteste zuerst
pub fn folders(root: &Path) -> Vec<PathBuf> {
    let all = std::fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path());
    let mut v: Vec<_> = all.filter(|p| p.join("crash.txt").exists()).collect();
    v.sort();
    v
}

/// Zeitpunkt in Weltzeit als Name, sortierbar: 2026-12-23_08-05-09
pub fn name(secs: u64) -> String {
    let (days, s) = ((secs / 86400) as i64, secs % 86400);
    // Tage seit 1970 in Jahr, Monat, Tag (Howard Hinnant, „civil_from_days“)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}_{:02}-{:02}-{:02}", s / 3600, s / 60 % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_are_dates() {
        assert_eq!(name(0), "1970-01-01_00-00-00");
        assert_eq!(name(951_782_400), "2000-02-29_00-00-00");
        assert_eq!(name(1_798_012_509), "2026-12-23_07-55-09");
    }
}

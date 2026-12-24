//! Welcher Thread rechnete wann auf welchem Kern woran. Anders als `scope` sieht das alle Threads zugleich, und nur für
//! kurze Zeit: Jeder Abschnitt wird einzeln aufgeschrieben. Schaut niemand hin, kostet es einen Vergleich.
mod sum;
mod sys;

use crate::Clock;
use std::{
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering::*},
    },
    time::Instant,
};
pub use sum::{Cores, Thread, flat, waits};

/// Mehr schreibt kein Thread auf: rund zehn Sekunden eines vollen Bildes
const MOST: usize = 200_000;

/// Ein Stück Arbeit. Stücke eines Threads stecken ineinander oder folgen aufeinander
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub name: &'static str,
    /// Nanosekunden, für alle Threads von demselben Augenblick an
    pub from: u64,
    pub to: u64,
    /// Auf diesem Kern endete es
    pub core: u16,
}
/// Alles, was ein Thread aufgeschrieben hat
#[derive(Clone, Debug)]
pub struct Lane {
    pub name: String,
    pub spans: Vec<Span>,
}
/// Eine Aufnahme von `start` bis `stop`
#[derive(Clone, Debug)]
pub struct Lanes {
    pub from: u64,
    pub to: u64,
    pub all: Vec<Lane>,
    /// Rechenzeit des ganzen Programms in dieser Zeit (ns), auch von Threads, die nichts aufschreiben
    pub burned: u64,
}
type Own = Arc<Mutex<Lane>>;
static ON: AtomicBool = AtomicBool::new(false);
static BEGAN: AtomicU64 = AtomicU64::new(0);
static BURNED: AtomicU64 = AtomicU64::new(0);
static ALL: Mutex<Vec<Own>> = Mutex::new(vec![]);
thread_local! {
    static MINE: Own = {
        let t = std::thread::current();
        let name = t.name().map_or_else(|| format!("{:?}", t.id()), String::from);
        let own = Own::new(Mutex::new(Lane { name, spans: vec![] }));
        lock(&ALL).push(own.clone());
        own
    };
}
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Wird gerade aufgeschrieben?
#[inline]
pub fn on() -> bool {
    ON.load(Relaxed)
}
/// Ab hier aufschreiben. Eine laufende Aufnahme beginnt von vorn
pub fn start() {
    lock(&ALL).iter().for_each(|l| lock(l).spans.clear());
    BURNED.store(sys::burned(), Relaxed);
    BEGAN.store(Clock::Wall.now(), Relaxed);
    ON.store(true, Release);
}
/// Ende der Aufnahme. Threads ohne Arbeit fehlen
pub fn stop() -> Lanes {
    ON.store(false, Release);
    let (from, to) = (BEGAN.load(Relaxed), Clock::Wall.now());
    let burned = sys::burned().saturating_sub(BURNED.load(Relaxed));
    let mut all = lock(&ALL);
    let take = |l: &Own| {
        let mut l = lock(l);
        Lane { name: l.name.clone(), spans: std::mem::take(&mut l.spans) }
    };
    let mut out: Vec<Lane> = all.iter().map(take).collect();
    // Wer inzwischen zu Ende ist, kommt nicht wieder
    all.retain(|l| Arc::strong_count(l) > 1);
    out.retain(|l| !l.spans.is_empty());
    Lanes { from, to, all: out, burned }
}
/// Dieser Thread hat von `from` bis `to` daran gerechnet, in der Zeit von `Clock::Wall`. Was begann, bevor jemand
/// hinsah, zählt ab da
pub fn note(name: &'static str, from: u64, to: u64) {
    if !on() {
        return;
    }
    let from = from.max(BEGAN.load(Relaxed));
    // Beim Ende eines Threads gibt es seine Liste nicht mehr
    let _ = MINE.try_with(|l| {
        let mut l = lock(l);
        if to > from && l.spans.len() < MOST {
            l.spans.push(Span { name, from, to, core: sys::core() });
        }
    });
}
/// Dasselbe für Arbeit, die gerade fertig ist
pub fn note_since(name: &'static str, begin: Instant) {
    if on() {
        let to = Clock::Wall.now();
        note(name, to.saturating_sub(begin.elapsed().as_nanos() as u64), to);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Die einzige Prüfung, die aufnimmt: Es gibt nur eine Aufnahme für alle Threads
    #[test]
    fn every_thread_writes_its_own_lane() {
        note("before", 0, u64::MAX);
        start();
        let t = Instant::now();
        std::thread::sleep(std::time::Duration::from_millis(2));
        note_since("here", t);
        let b = std::thread::Builder::new().name("other lane".into());
        b.spawn(move || note_since("there", t)).unwrap().join().unwrap();
        let got = stop();
        note("after", 0, u64::MAX);
        let find = |name: &str| got.all.iter().flat_map(|l| &l.spans).find(|s| s.name == name).copied();
        let other = got.all.iter().find(|l| l.name == "other lane").unwrap();
        assert_eq!(other.spans.len(), 1);
        assert!(find("there").is_some() && find("before").is_none() && find("after").is_none());
        let here = find("here").unwrap();
        assert!(here.from >= got.from && here.to <= got.to && here.to - here.from > 1_000_000, "{here:?}");
    }
}

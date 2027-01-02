mod sum;
mod sys;

use crate::{Clock, Instant};
use std::sync::{
    Arc, Mutex, MutexGuard, PoisonError,
    atomic::{AtomicBool, AtomicU64, Ordering::*},
};
use std::time::Duration;
pub use sum::{Cores, Thread, flat, waits};

const MOST: usize = 200_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub name: &'static str,
    pub from: u64,
    pub to: u64,
    pub core: u16,
}
#[derive(Clone, Debug)]
pub struct Lane {
    pub name: String,
    pub spans: Vec<Span>,
}
#[derive(Clone, Debug)]
pub struct Lanes {
    pub from: u64,
    pub to: u64,
    pub all: Vec<Lane>,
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

pub fn worked() -> Duration {
    Duration::from_nanos(sys::burned())
}
#[inline]
pub fn on() -> bool {
    ON.load(Relaxed)
}
pub fn start() {
    lock(&ALL).iter().for_each(|l| lock(l).spans.clear());
    BURNED.store(sys::burned(), Relaxed);
    BEGAN.store(Clock::Wall.now(), Relaxed);
    ON.store(true, Release);
}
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
    all.retain(|l| Arc::strong_count(l) > 1);
    out.retain(|l| !l.spans.is_empty());
    Lanes { from, to, all: out, burned }
}
pub fn note(name: &'static str, from: u64, to: u64) {
    if !on() {
        return;
    }
    let from = from.max(BEGAN.load(Relaxed));
    let _ = MINE.try_with(|l| {
        let mut l = lock(l);
        if to > from && l.spans.len() < MOST {
            l.spans.push(Span { name, from, to, core: sys::core() });
        }
    });
}
pub fn note_since(name: &'static str, begin: Instant) {
    note_last(name, begin.elapsed());
}
pub fn note_last(name: &'static str, took: Duration) {
    if on() {
        let to = Clock::Wall.now();
        note(name, to.saturating_sub(took.as_nanos() as u64), to);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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

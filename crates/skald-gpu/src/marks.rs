use parking_lot::Mutex;
use std::{collections::VecDeque, time::Instant};

const KEEP: usize = 2000;

#[derive(Clone, Debug)]
pub struct Mark {
    pub end: Instant,
    pub ms: f32,
    pub kind: &'static str,
    pub what: String,
    pub bytes: u64,
}
static MARKS: Mutex<VecDeque<Mark>> = Mutex::new(VecDeque::new());

pub fn mark(kind: &'static str, what: impl Into<String>, begin: Instant, bytes: u64) {
    let end = Instant::now();
    skald_work::lanes::note_last(kind, end - begin);
    let m = Mark { end, ms: (end - begin).as_secs_f32() * 1000.0, kind, what: what.into(), bytes };
    let mut v = MARKS.lock();
    if v.len() == KEEP {
        v.pop_front();
    }
    v.push_back(m);
}
pub fn slow<T>(what: &str, f: impl FnOnce() -> T) -> T {
    let begin = Instant::now();
    let r = f();
    let s = begin.elapsed().as_secs_f32();
    if s > 1.0 {
        log::info!("{what} took {s:.1} s to begin");
    }
    r
}
pub fn marks_since(t: Instant) -> Vec<Mark> {
    let v = MARKS.lock();
    let n = v.iter().rev().take_while(|m| m.end >= t).count();
    v.iter().skip(v.len() - n).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_what_is_new() {
        mark("load", "old", Instant::now(), 1);
        std::thread::sleep(std::time::Duration::from_millis(2));
        let t = Instant::now();
        mark("load", "new", t, 2);
        let v = marks_since(t);
        assert!(v.iter().any(|m| m.what == "new" && m.bytes == 2));
        assert!(!v.iter().any(|m| m.what == "old"));
    }
}

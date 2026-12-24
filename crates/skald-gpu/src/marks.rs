//! Merkzettel für Ruckler: Was neben dem Bild her geschieht (Laden, Bauen, Warten), mit Zeitpunkt und Dauer.
//! Wer später fragt, warum ein Bild so lange brauchte, findet hier, was in dieser Zeit lief.
use parking_lot::Mutex;
use std::{collections::VecDeque, time::Instant};

/// So viele Einträge bleiben liegen: genug für die letzten Sekunden, auch wenn viel geladen wird
const KEEP: usize = 2000;

#[derive(Clone, Debug)]
pub struct Mark {
    /// Als es fertig war
    pub end: Instant,
    pub ms: f32,
    /// Art: `upload`, `load`, `pipelines`, `wait`, `scene`, …
    pub kind: &'static str,
    pub what: String,
    pub bytes: u64,
}
static MARKS: Mutex<VecDeque<Mark>> = Mutex::new(VecDeque::new());

/// Etwas, das bei `begin` anfing, ist jetzt fertig.
pub fn mark(kind: &'static str, what: impl Into<String>, begin: Instant, bytes: u64) {
    let end = Instant::now();
    skald_work::lanes::note_since(kind, begin);
    let m = Mark { end, ms: (end - begin).as_secs_f32() * 1000.0, kind, what: what.into(), bytes };
    let mut v = MARKS.lock();
    if v.len() == KEEP {
        v.pop_front();
    }
    v.push_back(m);
}
/// Alles, was seit `t` fertig wurde, das Älteste zuerst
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

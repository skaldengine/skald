//! Stoppuhr für die Arbeit des Prozessors an einem Bild: was nach dem letzten [`lap`] kam, gehört zu diesem Namen.
//! Zählt nur, was der Faden tut, der das Bild vorbereitet. Kostet je Aufruf einen Blick auf die Uhr.
use std::{cell::RefCell, time::Instant};

#[derive(Default)]
struct Laps {
    last: Option<Instant>,
    all: Vec<(&'static str, f32)>,
}
thread_local!(static LAPS: RefCell<Laps> = RefCell::default());

/// Ein neues Bild beginnt
pub fn start_laps() {
    LAPS.with_borrow_mut(|l| {
        l.all.clear();
        l.last = Some(Instant::now());
    });
}
/// Bis hierher ging die Zeit an `name`
pub fn lap(name: &'static str) {
    LAPS.with_borrow_mut(|l| {
        let now = Instant::now();
        let ms = l.last.map_or(0.0, |t| (now - t).as_secs_f32() * 1000.0);
        l.last = Some(now);
        match l.all.iter_mut().find(|a| a.0 == name) {
            Some(a) => a.1 += ms,
            None => l.all.push((name, ms)),
        }
    });
}
/// Alle Abschnitte des letzten Bildes in ms
pub fn laps() -> Vec<(&'static str, f32)> {
    LAPS.with_borrow(|l| l.all.clone())
}

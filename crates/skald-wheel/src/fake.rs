use crate::{Bus, Force, Found, RUNS, Raw};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[derive(Debug, Default)]
struct State {
    all: Vec<(Found, Raw)>,
    felt: Option<(f64, Force)>,
}

#[derive(Clone, Debug, Default)]
pub struct Fake(Arc<Mutex<State>>);
impl Fake {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
    pub fn plug(&self, found: Found, raw: Raw) {
        self.unplug(&found.id);
        self.state().all.push((found, raw));
    }
    pub fn unplug(&self, id: &str) {
        self.state().all.retain(|d| d.0.id != id);
    }
    pub fn with(&self, id: &str, change: impl FnOnce(&mut Raw)) {
        if let Some(d) = self.state().all.iter_mut().find(|d| d.0.id == id) {
            change(&mut d.1);
        }
    }
    pub fn axis(&self, id: &str, k: usize, v: f32) {
        self.with(id, |r| r.axes[k] = v.clamp(0.0, 1.0));
    }
    pub fn button(&self, id: &str, k: usize, down: bool) {
        self.with(id, |r| r.press(k, down));
    }
    pub fn felt(&self, now: f64) -> Force {
        self.state().felt.filter(|f| now - f.0 < RUNS).map_or(Force::NONE, |f| f.1)
    }
}
impl Bus for Fake {
    fn look(&mut self) -> Vec<Found> {
        self.state().all.iter().map(|d| d.0.clone()).collect()
    }
    fn read(&mut self, id: &str) -> Option<Raw> {
        self.state().all.iter().find(|d| d.0.id == id).map(|d| d.1.clone())
    }
    fn push(&mut self, id: &str, force: Force, now: f64) {
        let mut s = self.state();
        if s.all.iter().any(|d| d.0.id == id && d.0.force) {
            s.felt = Some((now, force));
        }
    }
    fn rest(&mut self) {
        self.state().felt = None;
    }
}

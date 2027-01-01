use crate::{Bus, Force, Found, RUNS, Raw};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[derive(Debug, Default)]
struct State {
    all: Vec<(Found, Raw)>,
    felt: Option<(f64, Force)>,
    motor: Option<(String, Motor)>,
    speed: f32,
    hand: f32,
    last: Option<(f64, f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motor {
    pub pull: f32,
    pub rub: f32,
    pub stick: f32,
    pub drag: f32,
    pub range: f32,
}
impl Default for Motor {
    fn default() -> Self {
        Self { pull: 6000.0, rub: 100.0, stick: 0.0, drag: 2.0, range: 900.0 }
    }
}
impl State {
    fn turn(&mut self, torque: f32, now: f64) {
        let (last, old) = self.last.replace((now, torque)).unwrap_or((now, torque));
        let Some((id, m)) = &self.motor else { return };
        let Some(d) = self.all.iter_mut().find(|d| d.0.id == *id) else { return };
        let (half, step) = (m.range * 0.5, ((now - last).clamp(0.0, 0.05) * 0.25) as f32);
        let mut at = (d.1.axes[0] - 0.5) * m.range;
        for _ in 0..4 {
            let drive = m.pull * old + self.hand - m.drag * self.speed;
            let held = drive.abs() <= m.rub;
            if self.speed == 0.0 && drive.abs() <= m.rub.max(m.stick) {
                continue;
            }
            let way = if self.speed == 0.0 { drive } else { self.speed };
            let next = self.speed + (drive - m.rub.copysign(way)) * step;
            self.speed = if held && next * self.speed < 0.0 { 0.0 } else { next };
            at += self.speed * step;
            if at.abs() > half {
                (at, self.speed) = (half.copysign(at), 0.0);
            }
        }
        d.1.axes[0] = (at / m.range + 0.5).clamp(0.0, 1.0);
    }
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
    pub fn motor(&self, id: &str, m: Motor) {
        self.state().motor = Some((id.into(), m));
    }
    pub fn hand(&self, pull: f32) {
        self.state().hand = pull;
    }
    pub fn turned(&self) -> (f32, f32) {
        let s = self.state();
        let Some((id, m)) = &s.motor else { return (0.0, 0.0) };
        let at = s.all.iter().find(|d| d.0.id == *id).map_or(0.5, |d| d.1.axes[0]);
        ((at - 0.5) * m.range, s.speed)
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
            s.turn(force.torque, now);
        }
    }
    fn rest(&mut self) {
        self.state().felt = None;
    }
}

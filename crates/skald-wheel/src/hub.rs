use crate::guard::Guard;
use crate::{Force, Found, Raw};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const LOOKS: f64 = 3.0;

pub trait Bus {
    fn look(&mut self) -> Vec<Found>;
    fn read(&mut self, id: &str) -> Option<Raw>;
    fn push(&mut self, id: &str, force: Force, now: f64);
    fn rest(&mut self);
}

#[derive(Clone, Debug, PartialEq)]
struct Ask {
    id: String,
    at: f64,
    force: Force,
    strength: f32,
    flip: bool,
}
#[derive(Debug, Default)]
struct Shared {
    devices: Vec<(Found, Raw)>,
    taps: BTreeMap<String, u128>,
    ask: Option<Ask>,
    stop: bool,
}

struct Work<B> {
    bus: B,
    found: Vec<Found>,
    looked: Option<f64>,
    live: Vec<String>,
    guard: Guard,
    busy: Option<String>,
}
impl<B: Bus> Work<B> {
    fn new(bus: B) -> Self {
        Self { bus, found: vec![], looked: None, live: vec![], guard: Guard::default(), busy: None }
    }
    fn still(&mut self) {
        self.guard.let_go();
        if self.busy.take().is_some() {
            self.bus.rest();
        }
    }
    fn read(&mut self, now: f64) -> Vec<(Found, Raw)> {
        if self.looked.is_none_or(|t| now - t >= LOOKS) {
            (self.found, self.looked) = (self.bus.look(), Some(now));
        }
        let bus = &mut self.bus;
        let all: Vec<_> = self.found.iter().filter_map(|f| Some((f.clone(), bus.read(&f.id)?))).collect();
        self.live = all.iter().filter(|d| d.0.force).map(|d| d.0.id.clone()).collect();
        all
    }
    fn press(&mut self, now: f64, ask: Option<Ask>) {
        let ask = ask.filter(|a| self.live.contains(&a.id));
        let Some(a) = ask else { return self.still() };
        if self.busy.as_ref().is_some_and(|b| *b != a.id) {
            self.still();
        }
        self.guard.ask(a.at, a.force);
        let force = self.guard.force(now, a.strength, a.flip);
        if force == Force::NONE && now - a.at > 0.1 || a.strength <= 0.0 {
            return self.still();
        }
        self.bus.push(&a.id, force, now);
        self.busy = Some(a.id);
    }
}

pub struct Wheels {
    shared: Arc<Mutex<Shared>>,
    begun: Instant,
    thread: Option<JoinHandle<()>>,
}
fn open(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}
impl Wheels {
    pub fn start<B: Bus + 'static>(bus: impl FnOnce() -> Option<B> + Send + 'static) -> Option<Self> {
        let (shared, begun) = (Arc::new(Mutex::new(Shared::default())), Instant::now());
        let mine = shared.clone();
        let run = move || {
            let Some(bus) = bus() else { return };
            let mut w = Work::new(bus);
            loop {
                let now = begun.elapsed().as_secs_f64();
                let devices = w.read(now);
                let idle = devices.is_empty();
                let (ask, stop) = {
                    let mut s = open(&mine);
                    for (f, r) in &devices {
                        *s.taps.entry(f.id.clone()).or_default() |= r.buttons;
                    }
                    s.devices = devices;
                    (s.ask.clone(), s.stop)
                };
                if stop {
                    return w.still();
                }
                w.press(begun.elapsed().as_secs_f64(), ask);
                thread::sleep(Duration::from_millis(if idle { 50 } else { 4 }));
            }
        };
        let thread = thread::Builder::new().name("wheels".into()).spawn(run).ok()?;
        Some(Self { shared, begun, thread: Some(thread) })
    }
    #[cfg(all(windows, feature = "device"))]
    pub fn open() -> Option<Self> {
        Self::start(crate::direct::Direct::open)
    }
    #[cfg(not(all(windows, feature = "device")))]
    pub fn open() -> Option<Self> {
        None
    }
    pub fn now(&self) -> f64 {
        self.begun.elapsed().as_secs_f64()
    }
    pub fn alive(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }
    pub fn devices(&self) -> Vec<(Found, Raw)> {
        if !self.alive() {
            return vec![];
        }
        let mut s = open(&self.shared);
        let (mut all, taps) = (s.devices.clone(), std::mem::take(&mut s.taps));
        all.iter_mut().for_each(|(f, r)| r.buttons |= taps.get(&f.id).copied().unwrap_or(0));
        all
    }
    pub fn ask(&self, id: &str, force: Force, strength: f32, flip: bool) {
        let ask = Ask { id: id.into(), at: self.now(), force, strength, flip };
        open(&self.shared).ask = Some(ask);
    }
    pub fn let_go(&self) {
        open(&self.shared).ask = None;
    }
}
impl Drop for Wheels {
    fn drop(&mut self) {
        {
            let mut s = open(&self.shared);
            (s.stop, s.ask) = (true, None);
        }
        let Some(t) = self.thread.take() else { return };
        let begun = Instant::now();
        while !t.is_finished() && begun.elapsed() < Duration::from_millis(400) {
            thread::sleep(Duration::from_millis(2));
        }
        if t.is_finished() {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
#[path = "hub_tests.rs"]
mod tests;

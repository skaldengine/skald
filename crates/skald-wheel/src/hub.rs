use crate::pilot::Pilot;
use crate::rush::rush;
use crate::{Fake, Force, Found, Order, Raw, Word};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const LOOKS: f64 = 3.0;
const LATE: f64 = 0.01;

pub trait Bus {
    fn look(&mut self) -> Vec<Found>;
    fn read(&mut self, id: &str) -> Option<Raw>;
    fn push(&mut self, id: &str, force: Force, now: f64);
    fn rest(&mut self);
}

type Ask = (f64, Order);
#[derive(Debug, Default)]
struct Shared {
    devices: Vec<(Found, Raw)>,
    taps: BTreeMap<String, u128>,
    ask: Option<Ask>,
    words: Vec<(String, Word)>,
    stop: bool,
}

struct Work<B> {
    bus: B,
    found: Vec<Found>,
    looked: Option<f64>,
    live: Vec<(String, Raw)>,
    pilot: Pilot,
    words: Vec<(String, Word)>,
    busy: Option<String>,
    late: bool,
    quick: Option<bool>,
}
impl<B: Bus> Work<B> {
    fn new(bus: B) -> Self {
        let (pilot, words, live) = Default::default();
        Self { bus, found: vec![], looked: None, live, pilot, words, busy: None, late: false, quick: None }
    }
    fn rush(&mut self, on: bool) {
        if self.quick.is_some_and(|q| q != on) {
            self.quick = Some(rush(on));
        }
    }
    fn still(&mut self) {
        self.pilot.let_go();
        if self.busy.take().is_some() {
            self.bus.rest();
        }
    }
    fn read(&mut self, now: f64) -> Vec<(Found, Raw)> {
        if self.looked.is_none_or(|t| now - t >= LOOKS) && !self.pilot.busy() {
            self.rush(false);
            (self.found, self.looked) = (self.bus.look(), Some(now));
        }
        let bus = &mut self.bus;
        let all: Vec<_> = self.found.iter().filter_map(|f| Some((f.clone(), bus.read(&f.id)?))).collect();
        self.live = all.iter().filter(|d| d.0.force).map(|d| (d.0.id.clone(), d.1.clone())).collect();
        self.rush(!self.live.is_empty());
        all
    }
    fn press(&mut self, now: f64, ask: Option<Ask>) {
        let Some((at, o)) = ask else { return self.still() };
        let Some(k) = self.live.iter().position(|l| l.0 == o.id) else { return self.still() };
        if self.busy.as_ref().is_some_and(|b| *b != o.id) {
            self.still();
        }
        let (force, word) = self.pilot.force(now, at, &o, &self.live[k].1, self.late);
        self.words.extend(word.map(|w| (o.id.clone(), w)));
        if force == Force::NONE && o.old(now - at) || o.strength <= 0.0 {
            return self.still();
        }
        self.bus.push(&o.id, force, now);
        self.busy = Some(o.id);
    }
}

struct Hand {
    work: Work<Fake>,
    fake: Fake,
    now: f64,
}
pub struct Wheels {
    shared: Arc<Mutex<Shared>>,
    begun: Option<Instant>,
    thread: Option<JoinHandle<()>>,
    hand: Option<Mutex<Hand>>,
}
fn open<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}
fn round<B: Bus>(w: &mut Work<B>, shared: &Mutex<Shared>, clock: impl Fn() -> f64) -> Option<bool> {
    let now = clock();
    let devices = w.read(now);
    let idle = devices.is_empty();
    let (ask, stop) = {
        let mut s = open(shared);
        for (f, r) in &devices {
            *s.taps.entry(f.id.clone()).or_default() |= r.buttons;
        }
        s.devices = devices;
        s.words.append(&mut w.words);
        (s.ask.clone(), s.stop)
    };
    if stop {
        w.still();
        return None;
    }
    let after = clock();
    w.late = after - now > LATE;
    w.press(after, ask);
    Some(idle)
}
impl Wheels {
    pub fn start<B: Bus + 'static>(bus: impl FnOnce() -> Option<B> + Send + 'static) -> Option<Self> {
        let (shared, begun) = (Arc::new(Mutex::new(Shared::default())), Instant::now());
        let mine = shared.clone();
        let run = move || {
            let Some(bus) = bus() else { return };
            let mut w = Work { quick: Some(false), ..Work::new(bus) };
            while let Some(idle) = round(&mut w, &mine, || begun.elapsed().as_secs_f64()) {
                thread::sleep(Duration::from_millis(if idle { 50 } else { 4 }));
            }
        };
        let thread = thread::Builder::new().name("wheels".into()).spawn(run).ok()?;
        Some(Self { shared, begun: Some(begun), thread: Some(thread), hand: None })
    }
    pub fn by_hand(fake: Fake) -> Self {
        let hand = Hand { work: Work::new(fake.clone()), fake, now: 0.0 };
        Self { shared: Default::default(), begun: None, thread: None, hand: Some(Mutex::new(hand)) }
    }
    pub fn wait(&self, secs: f64) {
        let Some(hand) = &self.hand else { return };
        let h = &mut *open(hand);
        h.now += secs;
        let now = h.now;
        h.fake.pass(now);
        round(&mut h.work, &self.shared, || now);
    }
    pub fn look(&self) {
        if let Some(h) = &self.hand {
            open(h).work.looked = None;
        }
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
        self.told().or_else(|| Some(self.begun?.elapsed().as_secs_f64())).unwrap_or(0.0)
    }
    pub fn told(&self) -> Option<f64> {
        self.hand.as_ref().map(|h| open(h).now)
    }
    pub fn alive(&self) -> bool {
        self.hand.is_some() || self.thread.as_ref().is_some_and(|t| !t.is_finished())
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
    pub fn ask(&self, o: Order) {
        let at = self.now();
        open(&self.shared).ask = Some((at, o));
    }
    pub fn words(&self) -> Vec<(String, Word)> {
        std::mem::take(&mut open(&self.shared).words)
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
#[path = "pilot_tests.rs"]
mod pilot_tests;
#[cfg(test)]
#[path = "hub_tests.rs"]
mod tests;

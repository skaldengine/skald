mod judge;
mod margin;
mod old;
mod patience;
mod planner;
#[cfg(test)]
mod replay;

use super::Gpu;
use anyhow::Result;
use judge::Seen;
use parking_lot::Mutex;
use planner::{Planner, Rule};
use std::time::{Duration, Instant};

const AWAKE: Duration = Duration::from_micros(900);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hold {
    pub turn: f32,
    pub nap: f32,
    pub overslept: f32,
    pub fetch: f32,
    pub margin: f32,
    pub queue: f32,
    pub dry: bool,
    pub paused: bool,
}
impl Hold {
    pub fn wait(&self) -> f32 {
        self.turn + self.nap + self.overslept + self.fetch
    }
    pub fn ran_dry(&self) -> bool {
        self.dry && self.nap > 0.0
    }
}

struct State {
    planner: Planner,
    hold: Hold,
    sent: i64,
}
pub(crate) struct Rest {
    zero: Instant,
    state: Mutex<State>,
}
impl Rest {
    pub fn new() -> Self {
        let old = std::env::var("SKALD_LATENCY").is_ok_and(|v| v.trim() == "old");
        let state = State { planner: Planner::new(old), hold: Hold::default(), sent: 0 };
        Self { zero: Instant::now(), state: Mutex::new(state) }
    }
    fn at(&self, t: Instant) -> i64 {
        t.saturating_duration_since(self.zero).as_micros() as i64
    }
    pub fn sent(&self, dry: bool, queue: Duration) {
        let mut s = self.state.lock();
        s.sent = self.at(Instant::now());
        (s.hold.dry, s.hold.queue) = (dry, ms(queue));
    }
    pub fn fetched(&self, time: Duration) {
        self.state.lock().hold.fetch = ms(time);
    }
}
fn ms(d: Duration) -> f32 {
    d.as_secs_f32() * 1000.0
}
fn announce(pause: Option<i64>) {
    if let Some(p) = pause {
        log::info!("Low latency steps aside for {} s: too many frames began too late", p / 1_000_000);
    }
}

impl Gpu {
    pub fn rest(&self, work: Duration) -> Result<bool> {
        let begin = Instant::now();
        if self.is_low_latency_paused() {
            self.stay_awake();
            return Ok(false);
        }
        let last = (self.busy_ms() * 1000.0) as i64;
        let free = self.turn()?;
        let now = Instant::now();
        let (nap_for, margin) = {
            let mut s = self.rest.state.lock();
            let fetch = (s.hold.fetch * 1000.0) as i64;
            let free = free.map(|t| self.rest.at(t));
            announce({
                let seen = Seen { now: self.rest.at(now), sent: s.sent, dry: s.hold.dry, free, fetch };
                s.planner.review(seen)
            });
            let card = s.planner.card(last);
            let margin = s.planner.margin();
            let nap = free.map_or(0, |f| s.planner.nap(f, card, work.as_micros() as i64));
            (Duration::from_micros(nap as u64), Duration::from_micros(margin as u64))
        };
        let overslept = nap(nap_for);
        let (turn, nap, overslept, margin) = (ms(now - begin), ms(nap_for), ms(overslept), ms(margin));
        self.rest.state.lock().hold = Hold { turn, nap, overslept, margin, ..Hold::default() };
        Ok(true)
    }
    pub fn doze(&self, time: Duration) {
        let overslept = nap(time);
        let paused = self.is_low_latency_paused();
        let mut s = self.rest.state.lock();
        s.planner.forget();
        let (nap, overslept, margin) = (ms(time), ms(overslept), ms(super::SPARE));
        s.hold = Hold { nap, overslept, margin, paused, ..Hold::default() };
    }
    pub fn stay_awake(&self) {
        let paused = self.is_low_latency_paused();
        let mut s = self.rest.state.lock();
        s.planner.forget();
        s.hold = Hold { paused, ..Hold::default() };
    }
    pub fn began_too_late(&self) {
        announce(self.rest.state.lock().planner.late(self.rest.at(Instant::now())));
    }
    pub fn is_low_latency_paused(&self) -> bool {
        self.rest.state.lock().planner.is_paused(self.rest.at(Instant::now()))
    }
    pub fn safe_card_ms(&self) -> f32 {
        let last = (self.busy_ms() * 1000.0) as i64;
        self.rest.state.lock().planner.card(last) as f32 / 1000.0
    }
    pub fn latency_rule(&self) -> &'static str {
        if matches!(self.rest.state.lock().planner.rule, Rule::Old(_)) { "old" } else { "new" }
    }
    pub fn hold(&self) -> Hold {
        self.rest.state.lock().hold
    }
}

pub fn nap(time: Duration) -> Duration {
    if time.is_zero() {
        return Duration::ZERO;
    }
    let end = Instant::now() + time;
    if let Some(t) = time.checked_sub(AWAKE) {
        std::thread::sleep(t);
    }
    loop {
        let now = Instant::now();
        if now >= end {
            return now - end;
        }
        std::hint::spin_loop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_nap_is_never_too_short_and_says_how_much_too_long() {
        for ms in [0, 1, 4] {
            let (t, d) = (Instant::now(), Duration::from_millis(ms));
            let over = nap(d);
            let all = t.elapsed();
            assert!(all >= d + over, "{all:?} {over:?}");
        }
    }
    #[test]
    fn only_a_nap_can_let_the_card_run_dry() {
        let h = Hold { nap: 3.0, overslept: 0.5, fetch: 1.0, turn: 2.0, ..Hold::default() };
        assert_eq!(h.wait(), 6.5);
        assert!(!h.ran_dry() && Hold { dry: true, ..h }.ran_dry());
        assert!(!Hold { dry: true, ..Hold::default() }.ran_dry());
    }
}

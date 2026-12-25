mod frame;
mod pace;
mod packet;
mod stream;
#[cfg(test)]
mod tests;
mod window;

pub use pace::Pace;
pub use stream::MOST;

use crate::{
    line::{MS, MTU, SEC, Time},
    secret::TAG,
};
use pace::Clock;
use snow::StatelessTransportState;
use std::collections::{HashMap, VecDeque};
use stream::{Inlet, Outlet};
use window::Window;

pub const STREAMS: usize = 3;
pub const CONTROL: usize = 0;
pub const TALK: usize = 1;
pub const BULK: usize = 2;

pub const DATA: u8 = 0x40;
const FIXED: usize = 1 + 2 + TAG + 8;
pub const ROOM: usize = MTU - FIXED - 4;
const QUEUE: usize = 256;
const BEAT: Time = 200 * MS;
pub const SILENCE: Time = 10 * SEC;
const BYES: u32 = 10;

struct Sent {
    n: u64,
    at: Time,
    size: usize,
    parts: Vec<(usize, u64, usize)>,
    tag: Option<u32>,
}
struct Card {
    tag: Option<u32>,
    framed: bool,
    data: Vec<u8>,
}
pub struct Conn {
    noise: StatelessTransportState,
    next: u64,
    sent: VecDeque<Sent>,
    best: u64,
    seen: Window,
    owe: Option<Time>,
    fresh: Time,
    outs: [Outlet; STREAMS],
    ins: [Inlet; STREAMS],
    queue: VecDeque<Card>,
    parts: frame::Parts,
    split: HashMap<u32, (usize, bool)>,
    clock: Clock,
    pub pace: Pace,
    heard: Time,
    spoke: Time,
    pub fate: Vec<(u32, bool)>,
    pub letters: Vec<(usize, Vec<u8>)>,
    pub cards: Vec<Vec<u8>>,
    pub closed: Option<String>,
    farewell: Option<String>,
    byes: u32,
    pub tally: Tally,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Tally {
    pub sent: u64,
    pub sent_bytes: u64,
    pub got: u64,
    pub got_bytes: u64,
    pub lost: u64,
    pub bad: u64,
}

impl Conn {
    pub fn new(noise: StatelessTransportState, now: Time, most: f64) -> Self {
        Self {
            noise,
            next: 0,
            sent: VecDeque::new(),
            best: 0,
            seen: Window::default(),
            owe: None,
            fresh: now,
            outs: Default::default(),
            ins: Default::default(),
            queue: VecDeque::new(),
            parts: Default::default(),
            split: HashMap::new(),
            clock: Clock::default(),
            pace: Pace::new(most, now),
            heard: now,
            spoke: 0,
            fate: vec![],
            letters: vec![],
            cards: vec![],
            closed: None,
            farewell: None,
            byes: 0,
            tally: Tally::default(),
        }
    }
    pub fn write(&mut self, stream: usize, data: &[u8]) -> bool {
        self.outs[stream].write(data)
    }
    pub fn card(&mut self, tag: Option<u32>, data: Vec<u8>) {
        if self.queue.len() >= QUEUE
            && let Some(Card { tag: Some(t), .. }) = self.queue.pop_front()
        {
            self.fated(t, false);
        }
        if data.len() <= ROOM {
            self.queue.push_back(Card { tag, framed: false, data });
            return;
        }
        let split = self.parts.split(&data);
        match tag {
            Some(t) if split.is_empty() => self.fate.push((t, false)),
            Some(t) => {
                self.split.insert(t, (split.len(), false));
            }
            None => {}
        }
        self.queue.extend(split.into_iter().map(|data| Card { tag, framed: true, data }));
    }
    fn fated(&mut self, tag: u32, arrived: bool) {
        let Some((left, lost)) = self.split.get_mut(&tag) else {
            self.fate.push((tag, arrived));
            return;
        };
        *left -= 1;
        let (last, first) = (*left == 0, !arrived && !*lost);
        *lost |= !arrived;
        let whole = last && !*lost;
        if last {
            self.split.remove(&tag);
        }
        if first || whole {
            self.fate.push((tag, whole));
        }
    }
    pub fn close(&mut self, why: &str) {
        self.farewell = Some(why.chars().take(200).collect());
    }
    pub fn is_leaving(&self) -> bool {
        self.farewell.is_some()
    }
    pub fn said_bye(&self) -> Option<String> {
        self.farewell.clone().filter(|_| self.byes >= BYES)
    }
    pub fn is_dead(&self, now: Time, limit: Time) -> bool {
        now.saturating_sub(self.heard) > limit
    }
    pub fn quiet(&self, now: Time) -> Time {
        now.saturating_sub(self.heard)
    }
    pub fn rtt(&self) -> Time {
        self.clock.rtt()
    }
    pub fn jitter(&self) -> Time {
        self.clock.jitter()
    }
    pub fn is_idle(&self) -> bool {
        self.outs.iter().all(Outlet::is_empty) && self.queue.is_empty()
    }
    pub fn backlog(&self) -> usize {
        self.outs.iter().map(Outlet::len).sum()
    }
}

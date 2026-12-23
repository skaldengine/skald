//! Eine Verbindung: verschlüsselte Pakete mit Nummern und Bestätigungen, darin geordnete Ströme, die ankommen, und
//! Sendungen, die verloren gehen dürfen.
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

/// Ströme laufen unabhängig: Was in einem fehlt, hält die anderen nicht auf
pub const STREAMS: usize = 3;
/// Verwaltung der Verbindung
pub const CONTROL: usize = 0;
/// Nachrichten des Spiels
pub const TALK: usize = 1;
/// Großes, das Zeit hat
pub const BULK: usize = 2;

/// Erstes Byte jedes Pakets einer Verbindung
pub const DATA: u8 = 0x40;
/// Art, Nummer, Kennzeichen, Bestätigung
const FIXED: usize = 1 + 2 + TAG + 8;
/// So viel passt in eine Sendung, die nicht zerlegt wird
pub const ROOM: usize = MTU - FIXED - 4;
/// Sendungen, die warten dürfen. Die ältesten fallen heraus
const QUEUE: usize = 256;
/// Spätestens dann ein Lebenszeichen
const BEAT: Time = 200 * MS;
pub const SILENCE: Time = 10 * SEC;
/// So oft wird ein Abschied verschickt, bevor die Verbindung endet
const BYES: u32 = 10;

struct Sent {
    n: u64,
    at: Time,
    size: usize,
    parts: Vec<(usize, u64, usize)>,
    tag: Option<u32>,
}
/// Wartende Sendung. `framed`: Teil einer großen, hat schon seinen Kopf
struct Card {
    tag: Option<u32>,
    framed: bool,
    data: Vec<u8>,
}
pub struct Conn {
    noise: StatelessTransportState,
    next: u64,
    sent: VecDeque<Sent>,
    /// Größte bestätigte Nummer
    best: u64,
    seen: Window,
    /// Seit wann eine Bestätigung aussteht
    owe: Option<Time>,
    /// Wann das neueste Paket kam
    fresh: Time,
    outs: [Outlet; STREAMS],
    ins: [Inlet; STREAMS],
    queue: VecDeque<Card>,
    parts: frame::Parts,
    /// Zerlegte Sendungen mit Kennzeichen: wie viele Teile noch unterwegs sind, und ob schon einer verloren ging
    split: HashMap<u32, (usize, bool)>,
    clock: Clock,
    pub pace: Pace,
    heard: Time,
    spoke: Time,
    /// Bestätigte und verlorene Sendungen mit ihrer Nummer
    pub fate: Vec<(u32, bool)>,
    pub letters: Vec<(usize, Vec<u8>)>,
    pub cards: Vec<Vec<u8>>,
    /// Die andere Seite hat aufgelegt, mit diesem Grund
    pub closed: Option<String>,
    farewell: Option<String>,
    /// So oft ging der Abschied hinaus
    byes: u32,
    pub tally: Tally,
}
/// Zähler seit Beginn
#[derive(Clone, Copy, Debug, Default)]
pub struct Tally {
    pub sent: u64,
    pub sent_bytes: u64,
    pub got: u64,
    pub got_bytes: u64,
    pub lost: u64,
    /// Pakete, die nicht zu entschlüsseln oder unverständlich waren
    pub bad: u64,
}

impl Conn {
    /// `most`: höchste Rate in Bytes je Sekunde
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
    /// Kommt sicher und in der Reihenfolge dieses Stroms an. `false`: Es wartet schon zu viel, oder es ist zu groß
    pub fn write(&mut self, stream: usize, data: &[u8]) -> bool {
        self.outs[stream].write(data)
    }
    /// Kommt an oder nicht. Mit `tag` erfährt man es später in [`Self::fate`]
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
    /// Eine zerlegte Sendung kam erst an, wenn jeder Teil da ist, und ist mit dem ersten verloren, der fehlt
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
    /// Auflegen. Der Grund geht noch ein paar Mal hinaus
    pub fn close(&mut self, why: &str) {
        self.farewell = Some(why.chars().take(200).collect());
    }
    pub fn is_leaving(&self) -> bool {
        self.farewell.is_some()
    }
    /// Der eigene Abschied war oft genug draußen: Damit ist die Verbindung zu Ende, auch wenn drüben niemand hört
    pub fn said_bye(&self) -> Option<String> {
        self.farewell.clone().filter(|_| self.byes >= BYES)
    }
    /// Verstummt?
    pub fn is_dead(&self, now: Time, limit: Time) -> bool {
        now.saturating_sub(self.heard) > limit
    }
    /// Zeit seit dem letzten Paket der anderen Seite
    pub fn quiet(&self, now: Time) -> Time {
        now.saturating_sub(self.heard)
    }
    /// Hin und zurück
    pub fn rtt(&self) -> Time {
        self.clock.rtt()
    }
    /// Schwankung der Laufzeit
    pub fn jitter(&self) -> Time {
        self.clock.jitter()
    }
    /// Steht noch etwas aus, das ankommen muss?
    pub fn is_idle(&self) -> bool {
        self.outs.iter().all(Outlet::is_empty) && self.queue.is_empty()
    }
    /// Bytes, die in den Strömen noch unterwegs sind oder warten
    pub fn backlog(&self) -> usize {
        self.outs.iter().map(Outlet::len).sum()
    }
}

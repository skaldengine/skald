//! Ein Raum beim Vermittler, wer darin sitzt, und wie viel hindurchgeht.
use super::{Chair, post::Sit};
use crate::{
    line::{SEC, Time},
    secret::Key,
};
use std::{
    collections::{BTreeMap, HashMap},
    net::{IpAddr, SocketAddr},
};

/// Häuser, die sich ein Raum merkt
const HOUSES: usize = 4096;

/// Ein Eimer, der stetig volläuft und höchstens eine halbe Sekunde fasst
pub struct Bucket {
    left: f64,
    at: Time,
}
impl Bucket {
    pub const FULL: Self = Self { left: f64::MAX, at: 0 };
    pub fn take(&mut self, n: usize, rate: f64, now: Time) -> bool {
        let more = now.saturating_sub(self.at) as f64 * rate / SEC as f64;
        (self.left, self.at) = ((self.left + more).min(rate / 2.0), now);
        let ok = self.left >= n as f64;
        self.left -= if ok { n as f64 } else { 0.0 };
        ok
    }
    pub fn is_low(&self, rate: f64) -> bool {
        self.left < rate / 4.0
    }
}
pub struct Member {
    pub at: SocketAddr,
    pub house: u16,
    /// Seine letzte Meldung
    pub sit: Sit,
    /// Deren Nummer: Damit erkennt er Antworten
    pub nonce: u64,
    pub seen: Time,
    /// Wen er kennenlernen will. Vorgestellt werden nur zwei, die beide wollen
    pub wants: HashMap<u16, Time>,
}
pub struct Room {
    pub gate: [u8; 16],
    /// Daraus entstehen die Schlüssel für je zwei
    pub key: Key,
    pub owner: IpAddr,
    pub members: BTreeMap<u16, Member>,
    pub houses: BTreeMap<u16, IpAddr>,
    pub host: Option<u16>,
    pub next: u16,
    pub rate: Bucket,
    pub seen: Time,
}
impl Room {
    pub fn chair(&self, number: u16) -> Option<Chair> {
        self.members.get(&number).map(|m| Chair { house: m.house, number })
    }
    pub fn number(&mut self, was: Option<Chair>) -> u16 {
        let free = |n: &u16| *n != 0 && !self.members.contains_key(n);
        if let Some(n) = was.map(|c| c.number).filter(free) {
            return n;
        }
        // Eine Nummer kommt so spät wie möglich wieder
        let n = (0..=u16::MAX).map(|k| self.next.wrapping_add(k)).find(free).unwrap_or(1);
        self.next = n.wrapping_add(1);
        n
    }
    pub fn house(&mut self, ip: IpAddr, was: Option<Chair>) -> Option<u16> {
        if let Some(h) = self.houses.iter().find(|h| *h.1 == ip) {
            return Some(*h.0);
        }
        if self.houses.len() >= HOUSES {
            return None;
        }
        let free = |h: &u16| !self.houses.contains_key(h);
        let h = was.map(|c| c.house).filter(free).or_else(|| (0..=u16::MAX).find(free))?;
        self.houses.insert(h, ip);
        Some(h)
    }
}

use super::post::Probe;
use crate::{
    line::{MS, SEC, Time},
    secret::{Key, random},
};
use std::net::SocketAddr;

const LOST: Time = 2 * SEC;
const DOUBT: Time = 900 * MS;
const EAGER: Time = 4 * SEC;
const SPOTS: usize = 4;
const IDLE: Time = 60 * SEC;

pub struct Path {
    key: Option<Key>,
    spots: Vec<SocketAddr>,
    good: Option<SocketAddr>,
    base: u64,
    count: u64,
    next: Time,
    seen: Time,
    since: Time,
    ask: Time,
    asks: u32,
    pub used: Time,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Way {
    pub straight: Option<SocketAddr>,
    pub relay: bool,
}
impl Path {
    pub fn new(now: Time) -> Self {
        let base = u64::from_le_bytes(random());
        let (key, spots, good) = (None, vec![], None);
        Self { key, spots, good, base, count: 0, next: 0, seen: 0, since: now, ask: 0, asks: 0, used: now }
    }
    pub fn meet(&mut self, at: SocketAddr, near: Option<SocketAddr>, key: [u8; 16], now: Time) {
        let mut k = [0; 32];
        k[..16].copy_from_slice(&key);
        let fresh = self.key != Some(k) || !self.spots.contains(&at);
        self.key = Some(k);
        if fresh && self.good.is_none() {
            self.spots = near.into_iter().chain([at]).collect();
            (self.since, self.next) = (now, 0);
        }
    }
    pub fn way(&self, now: Time) -> Way {
        Way { straight: self.good, relay: self.good.is_none() || now.saturating_sub(self.seen) > DOUBT }
    }
    pub fn is_straight(&self) -> bool {
        self.good.is_some()
    }
    pub fn leads_to(&self, a: SocketAddr) -> bool {
        self.spots.contains(&a)
    }
    pub fn is_idle(&self, now: Time) -> bool {
        now.saturating_sub(self.used) > IDLE
    }
    pub fn tend(&mut self, own: u16, now: Time, mut send: impl FnMut(SocketAddr, &[u8])) -> bool {
        if self.good.is_some() && now.saturating_sub(self.seen) > LOST {
            (self.good, self.since, self.next, self.ask) = (None, now, 0, 0);
        }
        if let (Some(key), true) = (&self.key, now >= self.next) {
            self.count += 1;
            let p = Probe::new(false, own, self.base.wrapping_add(self.count), key).write();
            match self.good {
                Some(a) => send(a, &p),
                None => self.spots.iter().for_each(|a| send(*a, &p)),
            }
            self.next = now
                + match self.good {
                    Some(_) => 400 * MS,
                    None if now.saturating_sub(self.since) < EAGER => 200 * MS,
                    None => 5 * SEC,
                };
        }
        let ask = self.good.is_none() && now >= self.ask;
        if ask {
            self.ask = now + if self.key.is_some() { 15 * SEC } else { (SEC / 2) << self.asks.min(5) };
            self.asks += 1;
        }
        ask
    }
    pub fn hear(&mut self, p: &Probe, from: SocketAddr, own: u16, now: Time) -> Option<Vec<u8>> {
        let key = self.key.filter(|k| p.is_real(k))?;
        let at = self.spots.iter().position(|s| *s == from);
        if !p.echo {
            if at.is_none() {
                if self.spots.len() >= SPOTS
                    && let Some(k) = self.spots.iter().rposition(|s| Some(*s) != self.good)
                {
                    self.spots.remove(k);
                }
                self.spots.push(from);
            }
            if self.good.is_none() {
                self.next = 0;
            }
            return Some(Probe::new(true, own, p.count, &key).write());
        }
        let late = self.base.wrapping_add(self.count).wrapping_sub(p.count);
        let at = at.filter(|_| late < 6)?;
        let better = |g: &SocketAddr| self.spots.iter().position(|s| s == g).is_none_or(|k| at <= k);
        if self.good.as_ref().is_none_or(better) {
            (self.good, self.seen) = (Some(from), now);
        }
        None
    }
}

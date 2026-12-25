//! Der Vermittler selbst. Er weiß, wer in welchem Raum sitzt, und reicht weiter. Was in den Paketen steht, wie die Leute
//! heißen und was sie spielen, erfährt er nicht, und er schreibt nichts auf.
use super::{
    Chair,
    post::{self, No, Reply, Sit, WRAP},
    room::{Bucket, Member, Room},
};
use crate::{
    bits::{Bad, Got},
    door::{Gate, greet::read_head, home},
    line::{Line, MTU, SEC, Time},
    secret::{Key, random, same, seal},
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    net::{IpAddr, SocketAddr},
};

/// Wer so lange nichts sagt, sitzt nicht mehr da
const STAY: Time = 30 * SEC;
/// Nach so langer Stille darf ein anderer der Gastgeber sein
const HUSH: Time = 12 * SEC;
/// So lange wartet ein leerer Raum auf jemanden, der zurückkommt
const EMPTY: Time = 120 * SEC;
/// Räume, die eine Adresse zugleich offen hält
const OWN: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub rooms: usize,
    /// Plätze in einem Raum
    pub seats: usize,
    /// Plätze für eine Adresse, in allen Räumen zusammen. Der eigene Rechner zählt nicht
    pub each: usize,
    /// Bytes je Sekunde durch einen Raum
    pub room_rate: f64,
    /// Und durch alle zusammen
    pub rate: f64,
}
impl Default for Limits {
    fn default() -> Self {
        Self { rooms: 1000, seats: 64, each: 16, room_rate: 1.5e6, rate: 12e6 }
    }
}
pub struct Relay {
    limits: Limits,
    cookies: Key,
    rooms: HashMap<u32, Room>,
    chairs: HashMap<SocketAddr, (u32, u16)>,
    /// Fragen ohne und mit bewiesener Adresse
    asks: Gate,
    proven: Gate,
    rate: Bucket,
    owners: HashMap<IpAddr, Bucket>,
    tidied: Time,
    /// Weitergereichte Bytes, und die, für die kein Platz war
    pub passed: u64,
    pub dropped: u64,
}
impl Relay {
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            cookies: random(),
            rooms: HashMap::new(),
            chairs: HashMap::new(),
            asks: Gate::default(),
            proven: Gate::default(),
            rate: Bucket::FULL,
            owners: HashMap::new(),
            tidied: 0,
            passed: 0,
            dropped: 0,
        }
    }
    /// Räume und alle, die darin sitzen
    pub fn count(&self) -> (usize, usize) {
        (self.rooms.len(), self.chairs.len())
    }
    pub fn pump(&mut self, line: &mut dyn Line, now: Time) {
        let mut buf = [0; 2048];
        for _ in 0..16_384 {
            let Some((n, from)) = line.recv(&mut buf) else { break };
            // Unsinn von Fremden ist hier alltäglich
            let _ = self.take(&mut buf[..n], from, line, now);
        }
        if now.saturating_sub(self.tidied) >= SEC {
            self.tidied = now;
            self.tidy(now);
        }
    }
    fn take(&mut self, data: &mut [u8], from: SocketAddr, line: &mut dyn Line, now: Time) -> Got<()> {
        if let Some(to) = post::read_label(data) {
            if !self.chairs.contains_key(&from) && self.asks.pass(from, now, 5, 2000) {
                line.send(from, &[post::WHO]);
            }
            return self.pass(data, to, from, line, now).ok_or(Bad("place"));
        }
        let len = data.len();
        let (kind, _, nonce, mut r) = read_head(data)?;
        match kind {
            post::SIT => {}
            post::MEET => {
                let who = post::read_meet(&mut r)?;
                return self.meet(who, from, line, now).ok_or(Bad("place"));
            }
            post::GONE => {
                let me = r.long()?;
                if self.member(from).is_some_and(|m| m.sit.me == me) {
                    self.leave(from);
                }
                return Ok(());
            }
            _ => return Err(Bad("question")),
        }
        let Some((cookie, sit)) = post::read_sit(&mut r, len)? else {
            if self.asks.pass(from, now, 5, 2000) {
                line.send(from, &Reply::No(No::Form).write(nonce));
            }
            return Ok(());
        };
        let turn = now / (60 * SEC);
        let known = [turn, turn.saturating_sub(1)].iter().any(|t| same(&cookie, &self.cookie(from, *t)));
        // Fragen unter fremden Adressen nehmen denen nichts weg, die ihre schon bewiesen haben
        let gate = if known { &mut self.proven } else { &mut self.asks };
        if !gate.pass(from, now, 60, if known { 5000 } else { 20_000 }) {
            return Ok(());
        }
        let reply = if known {
            match self.sit(sit, nonce, from, now) {
                Ok(r) => r,
                Err(n) => Reply::No(n),
            }
        } else {
            Reply::Cookie(self.cookie(from, turn))
        };
        line.send(from, &reply.write(nonce));
        Ok(())
    }
    fn cookie(&self, from: SocketAddr, turn: u64) -> [u8; 16] {
        seal(&self.cookies, b"relay", &[from.to_string().as_bytes(), &turn.to_le_bytes()])
    }
    fn member(&self, at: SocketAddr) -> Option<&Member> {
        let (room, n) = self.chairs.get(&at)?;
        self.rooms.get(room)?.members.get(n)
    }
    /// Einen Platz nehmen oder behalten
    fn sit(&mut self, s: Sit, nonce: u64, from: SocketAddr, now: Time) -> Result<Reply, No> {
        match self.rooms.get(&s.room) {
            Some(r) if !same(&r.gate, &s.gate) => return Err(if s.lead { No::Taken } else { No::Unknown }),
            Some(_) => {}
            None if !s.lead => return Err(No::Unknown),
            None => self.open(&s, home(from.ip()), now)?,
        }
        // Dort saß vorher ein anderes Programm, oder dieses in einem anderen Raum
        if self.chairs.get(&from).is_some_and(|c| c.0 != s.room) || self.member(from).is_some_and(|m| m.sit.me != s.me)
        {
            self.leave(from);
        }
        let r = self.rooms.get_mut(&s.room).ok_or(No::Unknown)?;
        let old = r.members.iter().find(|m| m.1.sit.me == s.me).map(|m| (*m.0, m.1.at, m.1.house));
        let (number, house) = match old {
            Some((n, at, house)) => {
                // Sein Router gab ihm eine neue Adresse
                if at != from {
                    self.chairs.remove(&at);
                }
                (n, house)
            }
            None => {
                let mine = || self.chairs.keys().filter(|a| a.ip() == from.ip()).count();
                if !from.ip().is_loopback() && mine() >= self.limits.each {
                    return Err(No::Many);
                }
                if r.members.len() >= self.limits.seats {
                    return Err(No::Full);
                }
                (r.number(s.was), r.house(from.ip(), s.was).ok_or(No::Full)?)
            }
        };
        self.chairs.insert(from, (s.room, number));
        let wants = r.members.remove(&number).map(|m| m.wants).unwrap_or_default();
        r.members.insert(number, Member { at: from, house, sit: s, nonce, seen: now, wants });
        r.seen = now;
        let host = r.host.and_then(|h| r.members.get(&h)).filter(|m| now.saturating_sub(m.seen) < HUSH);
        if s.lead && host.is_none_or(|m| !m.sit.lead) {
            r.host = Some(number);
        }
        Ok(Reply::Sat { own: Chair { house, number }, host: r.host.and_then(|h| r.chair(h)) })
    }
    fn open(&mut self, s: &Sit, owner: IpAddr, now: Time) -> Result<(), No> {
        if self.rooms.len() >= self.limits.rooms {
            return Err(No::Busy);
        }
        if self.rooms.values().filter(|r| r.owner == owner).count() >= OWN && !owner.is_loopback() {
            return Err(No::Many);
        }
        let room = Room {
            gate: s.gate,
            key: random(),
            owner,
            members: BTreeMap::new(),
            houses: BTreeMap::new(),
            host: None,
            next: 1,
            rate: Bucket::FULL,
            seen: now,
        };
        self.rooms.insert(s.room, room);
        Ok(())
    }
    fn leave(&mut self, at: SocketAddr) {
        if let Some((room, n)) = self.chairs.remove(&at)
            && let Some(r) = self.rooms.get_mut(&room)
        {
            r.members.remove(&n);
            if r.host == Some(n) {
                r.host = None;
            }
        }
    }
    /// Ein Paket weiterreichen
    fn pass(&mut self, data: &mut [u8], to: Chair, from: SocketAddr, line: &mut dyn Line, now: Time) -> Option<()> {
        let (room, n) = *self.chairs.get(&from)?;
        let r = self.rooms.get_mut(&room)?;
        let own = r.chair(n)?;
        r.members.get_mut(&n)?.seen = now;
        let at = r.members.get(&to.number).filter(|m| m.house == to.house)?.at;
        if data.len() > WRAP + MTU {
            return None;
        }
        let size = data.len() + crate::line::HEAD;
        let (all, each) = (self.limits.rate, self.limits.room_rate);
        let mut fair = || {
            let share = self.owners.entry(r.owner).or_insert(Bucket::FULL).take(size, each.max(all / 4.0), now);
            share || r.owner.is_loopback() || !self.rate.is_low(all)
        };
        if !r.rate.take(size, each, now) || !fair() || !self.rate.take(size, all, now) {
            self.dropped += size as u64;
            return Some(());
        }
        self.passed += size as u64;
        post::label(data, own);
        line.send(at, data);
        Some(())
    }
    /// Zwei einander vorstellen, sobald beide wollen
    fn meet(&mut self, who: Chair, from: SocketAddr, line: &mut dyn Line, now: Time) -> Option<()> {
        let (room, n) = *self.chairs.get(&from)?;
        let r = self.rooms.get_mut(&room)?;
        let most = self.limits.seats;
        let a = r.members.get_mut(&n).filter(|m| m.sit.direct)?;
        a.wants.retain(|_, t| now.saturating_sub(*t) < STAY);
        if a.wants.len() < most {
            a.wants.insert(who.number, now);
        }
        let b = r.members.get(&who.number).filter(|m| m.house == who.house && m.sit.direct)?;
        if !b.wants.get(&n).is_some_and(|t| now.saturating_sub(*t) < STAY)
            || !r.rate.take(300, self.limits.room_rate, now)
        {
            return Some(());
        }
        let (low, high) = (n.min(who.number), n.max(who.number));
        let key = seal(&r.key, b"pair", &[&low.to_le_bytes(), &high.to_le_bytes()]);
        let (a, b) = ((n, r.members.get(&n)?), (who.number, b));
        for ((_, to), (other, m)) in [(a, b), (b, a)] {
            let near = m.sit.near.filter(|_| m.at.ip() == to.at.ip());
            let p = Reply::Peer { who: Chair { house: m.house, number: other }, at: m.at, near, key };
            line.send(to.at, &p.write(to.nonce));
        }
        Some(())
    }
    fn tidy(&mut self, now: Time) {
        let late = self.rooms.values().flat_map(|r| r.members.values());
        let late: Vec<_> = late.filter(|m| now.saturating_sub(m.seen) > STAY).map(|m| m.at).collect();
        late.into_iter().for_each(|a| self.leave(a));
        self.rooms.retain(|_, r| {
            if !r.members.is_empty() {
                r.seen = now;
            }
            now.saturating_sub(r.seen) < EMPTY
        });
        let owners: HashSet<IpAddr> = self.rooms.values().map(|r| r.owner).collect();
        self.owners.retain(|a, _| owners.contains(a));
    }
}

mod knock;
mod seats;

use super::{
    Pack, Password,
    folk::Folk,
    greet::{ASK, Info, KNOCK, read_ask, tell},
    seat::{Bans, Gate, Seat},
};
use crate::{
    conn::{CONTROL, Conn, DATA, SILENCE},
    directory::Listing,
    line::{Line, SEC, Time},
    secret::{Key, Pair, random},
};
use std::{collections::HashMap, net::SocketAddr, ops::Range};

pub struct Rules {
    pub game: u64,
    pub version: u64,
    pub packs: Vec<Pack>,
    pub players: usize,
    pub watchers: Range<usize>,
    pub per_address: usize,
    pub password: Password,
    pub tokens: Option<Key>,
    pub rate: f64,
    pub grace: Time,
    pub pair: Pair,
}
#[derive(Debug, PartialEq)]
pub enum News {
    Joined { seat: usize, again: bool },
    Lost { seat: usize },
    Left { seat: usize, why: String },
    Letter { seat: usize, stream: usize, data: Vec<u8> },
    Card { seat: usize, data: Vec<u8> },
}
pub(super) struct Pending {
    from: SocketAddr,
    nonce: u64,
    reply: Vec<u8>,
    conn: Conn,
    since: Time,
}
pub struct Host {
    pub rules: Rules,
    password: Key,
    pub info: Option<Info>,
    cookies: Key,
    seats: Vec<Option<Seat>>,
    pub(super) at: HashMap<SocketAddr, usize>,
    pub(super) pending: Vec<Pending>,
    knocks: Gate,
    proven: Gate,
    bans: Bans,
    leaving: Vec<(SocketAddr, Conn)>,
    asks: Gate,
    used: HashMap<u64, u64>,
    pub news: Vec<News>,
    pub listing: Option<Listing>,
    pub expected: Vec<SocketAddr>,
    waved: Time,
    pub(super) inside: Option<Key>,
    pub folk: Option<Folk>,
}
const LETTER: usize = 16 << 10;
const PENDING: usize = 48;
const GREETING: usize = 4 << 10;
const SHY: u64 = 128;

impl Host {
    pub fn new(rules: Rules) -> Self {
        let seats = (0..rules.players.max(rules.watchers.end)).map(|_| None).collect();
        let password = rules.password.key(&rules.pair.public);
        Self {
            rules,
            password,
            info: None,
            cookies: random(),
            seats,
            at: HashMap::new(),
            pending: vec![],
            knocks: Gate::default(),
            proven: Gate::default(),
            bans: Bans::default(),
            leaving: vec![],
            asks: Gate::default(),
            used: HashMap::new(),
            news: vec![],
            listing: None,
            expected: vec![],
            waved: 0,
            inside: None,
            folk: None,
        }
    }
    pub fn pump(&mut self, line: &mut dyn Line, now: Time) {
        line.tend(now);
        self.inside = line.room().map(|r| r.key());
        let mut buf = [0; 2048];
        for _ in 0..8192 {
            let Some((n, from)) = line.recv(&mut buf) else { break };
            self.take(&buf[..n], from, line, now);
        }
        self.tend(now);
    }
    pub fn take(&mut self, data: &[u8], from: SocketAddr, line: &mut dyn Line, now: Time) {
        match data.first() {
            Some(&DATA) => self.data(data, from, now),
            Some(&KNOCK) => drop(self.knock(data, from, line, now)),
            Some(&ASK) => {
                if let (Ok((game, nonce)), Some(i)) = (read_ask(data), &self.info)
                    && game == self.rules.game
                    && self.asks.pass(from, now, 5, 200)
                {
                    line.send(from, &tell(nonce, i));
                }
            }
            _ => {
                if let Some(l) = self.listing.as_mut().filter(|l| l.at == from)
                    && let Some(guest) = l.take(data)
                    && self.asks.pass(guest, now, 5, 200)
                {
                    line.send(guest, &super::wave());
                }
            }
        }
    }
    fn data(&mut self, data: &[u8], from: SocketAddr, now: Time) {
        let seat = self.at.get(&from).and_then(|k| self.seats[*k].as_mut());
        if seat.is_some_and(|s| s.receive(data, now)) {
            return;
        }
        if let Some(k) = self.pending.iter_mut().position(|p| p.from == from && p.conn.receive(data, now)) {
            let c = &mut self.pending[k].conn;
            let fine = c.read(GREETING) && c.tally.got <= SHY;
            if let Some((_, m)) = c.letters.iter().find(|l| l.0 == CONTROL).cloned() {
                let mut p = self.pending.swap_remove(k);
                p.conn.letters.clear();
                self.enter(p, &m, now);
            } else if !fine {
                self.pending.swap_remove(k);
            }
        }
    }
    pub fn tend(&mut self, now: Time) {
        self.pending.retain(|p| p.since == 0 || now.saturating_sub(p.since) < 5 * SEC);
        for k in 0..self.seats.len() {
            let Some(s) = &mut self.seats[k] else { continue };
            s.strikes = (s.strikes - 0.02).max(0.0);
            let mut end = None;
            if let Some((_, c)) = &mut s.line {
                if !c.read(LETTER) {
                    let why = "messages were too long or too many";
                    c.close(why);
                    end = Some(why.to_string());
                }
                let news = &mut self.news;
                news.extend(c.letters.drain(..).map(|(stream, data)| News::Letter { seat: k, stream, data }));
                news.extend(c.cards.drain(..).map(|data| News::Card { seat: k, data }));
                if let Some(why) = c.closed.take().or_else(|| c.said_bye()) {
                    end = Some(why);
                } else if c.is_dead(now, SILENCE / 2) {
                    self.at.extract_if(|_, v| *v == k).for_each(drop);
                    (s.line, s.gone) = (None, now);
                    self.news.push(News::Lost { seat: k });
                }
            } else if !s.local && now.saturating_sub(s.gone) > self.rules.grace {
                end = Some("timeout".into());
            }
            if let Some(why) = end {
                self.clear(k, why);
            }
        }
    }
    fn clear(&mut self, k: usize, why: String) {
        self.at.extract_if(|_, v| *v == k).for_each(drop);
        if let Some(s) = self.seats[k].take() {
            self.leaving.extend(s.line.filter(|(_, c)| c.is_leaving()));
            self.news.push(News::Left { seat: k, why });
        }
    }
    pub fn flush(&mut self, line: &mut dyn Line, now: Time) {
        for (at, c) in self.seats.iter_mut().flatten().filter_map(|s| s.line.as_mut()) {
            c.flush(line, *at, now);
        }
        self.leaving.drain(..).for_each(|(at, mut c)| c.flush(line, at, now));
        for p in self.pending.iter_mut().filter(|p| p.since == 0) {
            p.conn.flush(line, p.from, now);
        }
        self.pending.retain(|p| p.since != 0);
        if !self.expected.is_empty() && now.saturating_sub(self.waved) > SEC / 2 {
            self.waved = now;
            self.expected.retain(|a| !self.at.contains_key(a));
            self.expected.iter().for_each(|a| line.send(*a, &super::wave()));
        }
        if let (Some(l), Some(i)) = (&mut self.listing, &self.info) {
            l.flush(self.rules.game, i, line, now);
        }
    }
    pub fn kick(&mut self, k: usize, why: &str, line: &mut dyn Line, now: Time) {
        if let Some((at, mut c)) = self.seats.get_mut(k).and_then(Option::as_mut).and_then(|s| s.line.take()) {
            c.close(why);
            c.flush(line, at, now);
        }
        self.clear(k, why.into());
    }
    pub fn ban(&mut self, k: usize, long: Time, now: Time) {
        if let Some(ip) = self.seats.get(k).and_then(Option::as_ref).and_then(|s| s.home) {
            self.bans.add(ip, now.saturating_add(long));
        }
    }
    pub fn pardon(&mut self) {
        self.bans.lift();
    }
    pub fn strike(&mut self, k: usize, weight: f32) -> bool {
        self.seats.get_mut(k).and_then(Option::as_mut).is_some_and(|s| {
            s.strikes += weight;
            s.strikes > 100.0
        })
    }
    pub fn close(&mut self, why: &str, line: &mut dyn Line, now: Time) {
        (0..self.seats.len()).for_each(|k| self.kick(k, why, line, now));
        if let Some(l) = self.listing.take() {
            l.close(line);
        }
    }
}

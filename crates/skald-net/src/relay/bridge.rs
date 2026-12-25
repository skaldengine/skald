use super::{
    Chair, Code, HOST,
    code::gate,
    is_inside,
    path::Path,
    post::{self, No, Probe, Reply, Sit, WRAP},
};
use crate::{
    door::greet::read_head,
    line::{Line, MTU, SEC, Time, Udp},
    secret::{Key, random},
};
use std::{collections::BTreeMap, net::SocketAddr};

const BEAT: Time = 5 * SEC;
const SILENT: Time = 16 * SEC;
const PATHS: usize = 128;

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Asking,
    Open,
    Refused(No),
}
pub struct Bridge {
    line: Box<dyn Line>,
    relay: SocketAddr,
    code: Code,
    key: Key,
    sit: Sit,
    nonce: u64,
    cookie: [u8; 16],
    state: State,
    host: Option<Chair>,
    alias: Option<Chair>,
    paths: BTreeMap<Chair, Path>,
    now: Time,
    next: Time,
    tries: u32,
    heard: Time,
    asked: Time,
}
impl Bridge {
    pub fn open(line: Box<dyn Line>, relay: SocketAddr, direct: bool) -> Self {
        Self::open_as(line, relay, Code::new(), direct)
    }
    pub fn open_as(line: Box<dyn Line>, relay: SocketAddr, code: Code, direct: bool) -> Self {
        Self::new(line, relay, code, None, true, direct)
    }
    pub fn enter(line: Box<dyn Line>, relay: SocketAddr, code: Code, direct: bool) -> Self {
        Self::new(line, relay, code, None, false, direct)
    }
    fn new(line: Box<dyn Line>, relay: SocketAddr, code: Code, key: Option<Key>, lead: bool, direct: bool) -> Self {
        let key = key.unwrap_or_else(|| code.key());
        let near = line.port().filter(|_| direct).and_then(|p| Some(SocketAddr::new(Udp::own_ip()?, p)));
        let me = u64::from_le_bytes(random());
        let sit = Sit { room: code.room, gate: gate(&key), me, lead, direct, near, was: None };
        Self {
            line,
            relay,
            code,
            key,
            sit,
            nonce: u64::from_le_bytes(random()),
            cookie: [0; 16],
            state: State::Asking,
            host: None,
            alias: None,
            paths: BTreeMap::new(),
            now: 0,
            next: 0,
            tries: 0,
            heard: 0,
            asked: 0,
        }
    }
    pub fn code(&self) -> Option<Code> {
        (self.state == State::Open).then_some(self.code)
    }
    pub fn key(&self) -> Key {
        self.key
    }
    pub fn seek_host(&mut self) {
        self.alias = None;
    }
    pub fn lead(&mut self) {
        (self.sit.lead, self.next) = (true, 0);
    }
    pub fn fault(&self) -> Option<&'static str> {
        match self.state {
            State::Refused(n) => Some(n.text()),
            State::Asking if self.tries > 3 => Some("the relay does not answer"),
            _ => None,
        }
    }
    pub fn is_refused(&self) -> bool {
        matches!(self.state, State::Refused(_)) && !self.sit.lead && self.sit.was.is_none()
    }
    pub fn ways(&self) -> (usize, usize) {
        let live = self.paths.values().filter(|p| self.now.saturating_sub(p.used) < 5 * SEC);
        live.fold((0, 0), |n, p| if p.is_straight() { (n.0 + 1, n.1) } else { (n.0, n.1 + 1) })
    }
    fn name(&self, c: Chair) -> SocketAddr {
        if self.alias == Some(c) { HOST } else { c.addr() }
    }
    fn reply(&mut self, r: Reply) {
        self.heard = self.now;
        match r {
            Reply::Cookie(c) => (self.cookie, self.next) = (c, 0),
            Reply::Sat { own, host } => {
                if self.sit.was.replace(own).is_some_and(|w| w != own) {
                    self.alias = None;
                    self.paths.clear();
                }
                (self.state, self.host, self.tries) = (State::Open, host, 0);
            }
            Reply::No(No::Taken) if self.sit.lead && self.sit.was.is_none() => {
                self.code = Code::new();
                self.key = self.code.key();
                (self.sit.room, self.sit.gate, self.next) = (self.code.room, gate(&self.key), 0);
            }
            Reply::No(No::Unknown) if self.sit.was.is_some() => {
                (self.state, self.next) = (State::Asking, self.now + SEC / 4);
            }
            Reply::No(n) => self.state = State::Refused(n),
            Reply::Peer { who, at, near, key } => {
                if self.sit.direct && (self.paths.len() < PATHS || self.paths.contains_key(&who)) {
                    self.paths.entry(who).or_insert_with(|| Path::new(self.now)).meet(at, near, key, self.now);
                }
            }
        }
    }
    fn hear_relay(&mut self, data: &[u8]) {
        if data == [post::WHO] && self.now.saturating_sub(self.asked) > SEC {
            (self.asked, self.next) = (self.now, 0);
        }
        if let Ok((kind, _, nonce, mut r)) = read_head(data)
            && nonce == self.nonce
            && let Ok(r) = Reply::read(kind, &mut r)
        {
            self.reply(r);
        }
    }
    fn hear_probe(&mut self, data: &[u8], from: SocketAddr) {
        let (Ok(p), Some(own)) = (Probe::read(data), self.sit.was) else { return };
        let path = self.paths.iter_mut().find(|c| c.0.number == p.from);
        if let Some(b) = path.and_then(|(_, path)| path.hear(&p, from, own.number, self.now)) {
            self.line.send(from, &b);
        }
    }
}
impl Line for Bridge {
    fn send(&mut self, to: SocketAddr, data: &[u8]) {
        if !is_inside(to) {
            return self.line.send(to, data);
        }
        if to == HOST && self.alias.is_none() {
            self.alias = self.host;
        }
        let who = if to == HOST { self.alias } else { Chair::of(to) };
        let (Some(who), Some(_)) = (who, self.sit.was) else { return };
        if data.len() > MTU || (self.paths.len() >= PATHS && !self.paths.contains_key(&who)) {
            return;
        }
        let path = self.paths.entry(who).or_insert_with(|| Path::new(self.now));
        path.used = self.now;
        let way = path.way(self.now);
        if let Some(a) = way.straight {
            self.line.send(a, data);
        }
        if way.relay {
            let mut b = [0; WRAP + MTU];
            post::label(&mut b, who);
            b[WRAP..WRAP + data.len()].copy_from_slice(data);
            self.line.send(self.relay, &b[..WRAP + data.len()]);
        }
    }
    fn recv(&mut self, buf: &mut [u8]) -> Option<(usize, SocketAddr)> {
        for _ in 0..4096 {
            let (n, from) = self.line.recv(buf)?;
            if from == self.relay {
                if let Some(c) = post::read_label(&buf[..n]) {
                    buf.copy_within(WRAP..n, 0);
                    return Some((n - WRAP, self.name(c)));
                }
                self.hear_relay(&buf[..n]);
            } else if matches!(buf[..n].first(), Some(&(post::PROBE | post::ECHO))) {
                self.hear_probe(&buf[..n], from);
            } else if let Some(c) = self.paths.iter().find(|p| p.1.leads_to(from)).map(|p| *p.0) {
                return Some((n, self.name(c)));
            } else if !is_inside(from) {
                return Some((n, from));
            }
        }
        None
    }
    fn port(&self) -> Option<u16> {
        self.line.port()
    }
    fn tend(&mut self, now: Time) {
        self.now = now;
        self.line.tend(now);
        if self.state == State::Open && now.saturating_sub(self.heard) > SILENT {
            self.state = State::Asking;
        }
        if now >= self.next && !self.is_refused() {
            self.tries += (self.state != State::Open) as u32;
            self.next = now
                + match self.state {
                    State::Open => BEAT,
                    State::Asking => (SEC / 5) << self.tries.min(4),
                    State::Refused(_) => 10 * SEC,
                };
            self.line.send(self.relay, &post::sit(self.nonce, &self.cookie, &self.sit));
        }
        self.paths.retain(|_, p| !p.is_idle(now));
        let Some(own) = self.sit.was.filter(|_| self.sit.direct) else { return };
        for (who, p) in &mut self.paths {
            if p.tend(own.number, now, |a, b| self.line.send(a, b)) {
                self.line.send(self.relay, &post::meet(self.nonce, *who));
            }
        }
    }
    fn beside(&self, line: Box<dyn Line>) -> Box<dyn Line> {
        Box::new(Self::new(line, self.relay, self.code, Some(self.key), false, self.sit.direct))
    }
    fn room(&mut self) -> Option<&mut Bridge> {
        Some(self)
    }
}
impl Drop for Bridge {
    fn drop(&mut self) {
        if self.sit.was.is_some() {
            (0..2).for_each(|_| self.line.send(self.relay, &post::gone(self.nonce, self.sit.me)));
        }
    }
}

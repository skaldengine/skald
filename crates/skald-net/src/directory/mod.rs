use crate::{
    bits::{Bad, Got, Reader, Writer},
    door::{
        Gate, Info,
        greet::{VERSION, head, read_head},
    },
    line::{Line, SEC, Time},
    secret::{Key, random, same, seal},
};
use std::{
    collections::BTreeMap,
    net::{IpAddr, Ipv4Addr, SocketAddr},
};

pub const PORT: u16 = 7460;
const ENTER: u8 = 0x20;
const COOKIE: u8 = 0x21;
const SEEK: u8 = 0x22;
const FOUND: u8 = 0x23;
const MEET: u8 = 0x24;
const COME: u8 = 0x25;
const GONE: u8 = 0x26;
const PADDED: usize = 600;
const STAY: Time = 30 * SEC;
const MOST: usize = 5000;
const EACH: usize = 8;

pub fn write_addr(w: &mut Writer, a: SocketAddr) {
    let ip = if let IpAddr::V4(i) = a.ip() { i } else { Ipv4Addr::UNSPECIFIED };
    w.put(ip.to_bits(), 32);
    w.put(a.port() as u32, 16);
}
pub fn read_addr(r: &mut Reader) -> Got<SocketAddr> {
    let ip = Ipv4Addr::from_bits(r.get(32)?);
    let port = r.get(16)? as u16;
    if ip.is_unspecified() || ip.is_multicast() || ip.is_broadcast() || port == 0 {
        return Err(Bad("address"));
    }
    Ok(SocketAddr::from((ip, port)))
}
fn question(kind: u8, nonce: u64, cookie: &[u8; 16], f: impl FnOnce(&mut Writer)) -> Vec<u8> {
    let mut w = head(kind, nonce);
    w.bytes(cookie);
    f(&mut w);
    let mut b = w.done();
    b.resize(b.len().max(PADDED), 0);
    b
}
fn reply(data: &[u8], nonce: u64) -> Got<(u8, Reader<'_>)> {
    let (kind, v, n, r) = read_head(data)?;
    if v == VERSION && n == nonce { Ok((kind, r)) } else { Err(Bad("answer")) }
}
fn read_cookie(mut r: Reader) -> Got<[u8; 16]> {
    r.bytes(16)?.try_into().map_err(|_| Bad("cookie"))
}
fn number() -> u64 {
    u64::from_le_bytes(random())
}

struct Entry {
    game: u64,
    info: Info,
    seen: Time,
    nonce: u64,
}
pub struct Directory {
    key: Key,
    list: BTreeMap<SocketAddr, Entry>,
    asks: Gate,
    proven: Gate,
    pub only: Vec<u64>,
}
impl Default for Directory {
    fn default() -> Self {
        Self { key: random(), list: BTreeMap::new(), asks: Gate::default(), proven: Gate::default(), only: vec![] }
    }
}
impl Directory {
    pub fn len(&self) -> usize {
        self.list.len()
    }
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
    pub fn games(&self) -> impl Iterator<Item = (SocketAddr, u64, &Info)> {
        self.list.iter().map(|(at, e)| (*at, e.game, &e.info))
    }
    pub fn pump(&mut self, line: &mut dyn Line, now: Time) {
        let mut buf = [0; 2048];
        for _ in 0..8192 {
            let Some((n, from)) = line.recv(&mut buf) else { break };
            let _ = self.take(&buf[..n], from, line, now);
        }
        self.list.retain(|_, e| now.saturating_sub(e.seen) < STAY);
    }
    fn cookie(&self, from: SocketAddr, turn: u64) -> [u8; 16] {
        seal(&self.key, b"directory", &[from.to_string().as_bytes(), &turn.to_le_bytes()])
    }
    fn take(&mut self, data: &[u8], from: SocketAddr, line: &mut dyn Line, now: Time) -> Got<()> {
        if data.len() < PADDED {
            return Err(Bad("question"));
        }
        let (kind, version, nonce, mut r) = read_head(data)?;
        if version != VERSION {
            return Err(Bad("version"));
        }
        let cookie: [u8; 16] = r.bytes(16)?.try_into().map_err(|_| Bad("cookie"))?;
        let turn = now / (60 * SEC);
        let known = [turn, turn.saturating_sub(1)].iter().any(|t| same(&cookie, &self.cookie(from, *t)));
        let gate = if known { &mut self.proven } else { &mut self.asks };
        if !gate.pass(from, now, 30, if known { 2000 } else { 20_000 }) {
            return Ok(());
        }
        if !known {
            let mut w = head(COOKIE, nonce);
            w.bytes(&self.cookie(from, turn));
            line.send(from, &w.done());
            return Ok(());
        }
        match kind {
            ENTER => {
                let (game, info) = (r.long()?, Info::read(&mut r)?);
                if !self.only.is_empty() && !self.only.contains(&game) {
                    return Ok(());
                }
                let port = |p| SocketAddr::new(from.ip(), p);
                let same_ip = self.list.range(port(0)..=port(u16::MAX)).filter(|a| *a.0 != from).count();
                if same_ip < EACH && (self.list.len() < MOST || self.list.contains_key(&from)) {
                    self.list.insert(from, Entry { game, info, seen: now, nonce });
                }
            }
            GONE => drop(self.list.remove(&from)),
            SEEK => {
                let game = r.long()?;
                let all: Vec<_> = self.list.iter().filter(|e| e.1.game == game).take(200).collect();
                for part in all.chunks(3) {
                    let mut w = head(FOUND, nonce);
                    w.put(part.len() as u32, 4);
                    for (at, e) in part {
                        write_addr(&mut w, **at);
                        e.info.write(&mut w);
                    }
                    line.send(from, &w.done());
                }
            }
            MEET => {
                let to = read_addr(&mut r)?;
                if let Some(e) = self.list.get(&to) {
                    let mut w = head(COME, e.nonce);
                    write_addr(&mut w, from);
                    line.send(to, &w.done());
                }
            }
            _ => {}
        }
        Ok(())
    }
}
pub struct Listing {
    pub at: SocketAddr,
    nonce: u64,
    cookie: [u8; 16],
    next: Time,
}
impl Listing {
    pub fn new(at: SocketAddr) -> Self {
        Self { at, nonce: number(), cookie: [0; 16], next: 0 }
    }
    pub fn take(&mut self, data: &[u8]) -> Option<SocketAddr> {
        let (kind, mut r) = reply(data, self.nonce).ok()?;
        match kind {
            COOKIE => {
                (self.cookie, self.next) = (read_cookie(r).ok()?, 0);
                None
            }
            COME => read_addr(&mut r).ok(),
            _ => None,
        }
    }
    pub fn flush(&mut self, game: u64, info: &Info, line: &mut dyn Line, now: Time) {
        if now >= self.next {
            self.next = now + 10 * SEC;
            let b = question(ENTER, self.nonce, &self.cookie, |w| {
                w.long(game);
                info.write(w);
            });
            line.send(self.at, &b);
        }
    }
    pub fn close(&self, line: &mut dyn Line) {
        line.send(self.at, &question(GONE, self.nonce, &self.cookie, |_| {}));
    }
}
pub struct Meeting {
    nonce: u64,
    cookie: [u8; 16],
}
impl Default for Meeting {
    fn default() -> Self {
        Self { nonce: number(), cookie: [0; 16] }
    }
}
impl Meeting {
    pub fn take(&mut self, data: &[u8]) {
        if let Ok(Answer::Cookie(c)) = answer(data, self.nonce) {
            self.cookie = c;
        }
    }
    pub fn ask(&self, server: SocketAddr) -> Vec<u8> {
        question(MEET, self.nonce, &self.cookie, |w| write_addr(w, server))
    }
}
pub fn seek(nonce: u64, cookie: &[u8; 16], game: u64) -> Vec<u8> {
    question(SEEK, nonce, cookie, |w| w.long(game))
}
pub enum Answer {
    Cookie([u8; 16]),
    Games(Vec<(SocketAddr, Info)>),
}
pub fn answer(data: &[u8], nonce: u64) -> Got<Answer> {
    let (kind, mut r) = reply(data, nonce)?;
    match kind {
        COOKIE => return read_cookie(r).map(Answer::Cookie),
        FOUND => {}
        _ => return Err(Bad("answer")),
    }
    let n = r.get(4)?;
    (0..n).map(|_| Ok((read_addr(&mut r)?, Info::read(&mut r)?))).collect::<Got<_>>().map(Answer::Games)
}

#[cfg(test)]
mod tests;

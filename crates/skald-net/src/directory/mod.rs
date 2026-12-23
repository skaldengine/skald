//! Verzeichnis offener Spiele. Server tragen sich ein, Suchende bekommen die Liste, und wer beitreten will, lässt den
//! Server bitten, ihm zu winken: Danach lassen beide Router die Pakete durch. Gemerkt wird nichts außer der Liste.
//!
//! Auch hier beweist jeder erst mit einem Keks, dass seine Adresse stimmt. Die Liste selbst ist öffentlich.
use crate::{
    bits::{Bad, Got, Reader, Writer},
    door::{
        Info,
        greet::{head, read_head},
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
/// Fragen sind aufgefüllt, damit keine Antwort ohne Keks länger ist
const PADDED: usize = 600;
/// So lange gilt ein Eintrag ohne Lebenszeichen
const STAY: Time = 30 * SEC;
/// Einträge insgesamt und je Adresse
const MOST: usize = 5000;
const EACH: usize = 8;

fn write_addr(w: &mut Writer, a: SocketAddr) {
    // Alles hier spricht IPv4
    let ip = if let IpAddr::V4(i) = a.ip() { i } else { Ipv4Addr::UNSPECIFIED };
    w.put(ip.to_bits(), 32);
    w.put(a.port() as u32, 16);
}
fn read_addr(r: &mut Reader) -> Got<SocketAddr> {
    let ip = Ipv4Addr::from_bits(r.get(32)?);
    let port = r.get(16)? as u16;
    if ip.is_unspecified() || ip.is_multicast() || ip.is_broadcast() || port == 0 {
        return Err(Bad("address"));
    }
    Ok(SocketAddr::from((ip, port)))
}
fn question(kind: u8, cookie: &[u8; 16], f: impl FnOnce(&mut Writer)) -> Vec<u8> {
    let mut w = head(kind, 0);
    w.bytes(cookie);
    f(&mut w);
    let mut b = w.done();
    b.resize(b.len().max(PADDED), 0);
    b
}
/// Keks aus einer Antwort
fn cookie_in(data: &[u8]) -> Option<[u8; 16]> {
    let (kind, _, _, mut r) = read_head(data).ok()?;
    if kind != COOKIE { None } else { r.bytes(16).ok()?.try_into().ok() }
}

struct Entry {
    game: u64,
    info: Info,
    seen: Time,
}
/// Das Verzeichnis selbst
pub struct Directory {
    key: Key,
    list: BTreeMap<SocketAddr, Entry>,
    second: Time,
    count: BTreeMap<IpAddr, u32>,
}
impl Default for Directory {
    fn default() -> Self {
        Self { key: random(), list: BTreeMap::new(), second: 0, count: BTreeMap::new() }
    }
}
impl Directory {
    pub fn len(&self) -> usize {
        self.list.len()
    }
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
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
        if self.second != now / SEC {
            self.second = now / SEC;
            self.count.clear();
        }
        let n = self.count.entry(from.ip()).or_default();
        *n += 1;
        if *n > 30 || data.len() < PADDED {
            return Ok(());
        }
        let (kind, _, _, mut r) = read_head(data)?;
        let cookie: [u8; 16] = r.bytes(16)?.try_into().map_err(|_| Bad("cookie"))?;
        let turn = now / (60 * SEC);
        if ![turn, turn.saturating_sub(1)].iter().any(|t| same(&cookie, &self.cookie(from, *t))) {
            let mut w = head(COOKIE, 0);
            w.bytes(&self.cookie(from, turn));
            line.send(from, &w.done());
            return Ok(());
        }
        match kind {
            ENTER => {
                let (game, info) = (r.long()?, Info::read(&mut r)?);
                let same_ip = self.list.keys().filter(|a| a.ip() == from.ip() && **a != from).count();
                if same_ip < EACH && (self.list.len() < MOST || self.list.contains_key(&from)) {
                    self.list.insert(from, Entry { game, info, seen: now });
                }
            }
            GONE => drop(self.list.remove(&from)),
            SEEK => {
                let game = r.long()?;
                let all: Vec<_> = self.list.iter().filter(|e| e.1.game == game).take(200).collect();
                for part in all.chunks(5) {
                    let mut w = head(FOUND, 0);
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
                if self.list.contains_key(&to) {
                    let mut w = head(COME, 0);
                    write_addr(&mut w, from);
                    line.send(to, &w.done());
                }
            }
            _ => {}
        }
        Ok(())
    }
}
/// Eintrag eines Servers, wird über dessen eigenen Anschluss gepflegt
pub struct Listing {
    pub at: SocketAddr,
    cookie: [u8; 16],
    next: Time,
}
impl Listing {
    pub fn new(at: SocketAddr) -> Self {
        Self { at, cookie: [0; 16], next: 0 }
    }
    /// Post vom Verzeichnis. Gibt jemanden zurück, dem zu winken ist
    pub fn take(&mut self, data: &[u8]) -> Option<SocketAddr> {
        if let Some(c) = cookie_in(data) {
            (self.cookie, self.next) = (c, 0);
            return None;
        }
        let (kind, _, _, mut r) = read_head(data).ok()?;
        if kind == COME { read_addr(&mut r).ok() } else { None }
    }
    pub fn flush(&mut self, game: u64, info: &Info, line: &mut dyn Line, now: Time) {
        if now >= self.next {
            // Oft genug, dass auch der Router die Verbindung offen hält
            self.next = now + 10 * SEC;
            let b = question(ENTER, &self.cookie, |w| {
                w.long(game);
                info.write(w);
            });
            line.send(self.at, &b);
        }
    }
    pub fn close(&self, line: &mut dyn Line) {
        line.send(self.at, &question(GONE, &self.cookie, |_| {}));
    }
}
/// Bitte eines Gastes an das Verzeichnis
#[derive(Default)]
pub struct Meeting([u8; 16]);
impl Meeting {
    pub fn take(&mut self, data: &[u8]) {
        self.0 = cookie_in(data).unwrap_or(self.0);
    }
    pub fn ask(&self, server: SocketAddr) -> Vec<u8> {
        question(MEET, &self.0, |w| write_addr(w, server))
    }
}
/// Frage nach allen Spielen dieser Nummer
pub fn seek(cookie: &[u8; 16], game: u64) -> Vec<u8> {
    question(SEEK, cookie, |w| w.long(game))
}
pub enum Answer {
    Cookie([u8; 16]),
    Games(Vec<(SocketAddr, Info)>),
}
pub fn answer(data: &[u8]) -> Got<Answer> {
    if let Some(c) = cookie_in(data) {
        return Ok(Answer::Cookie(c));
    }
    let (kind, _, _, mut r) = read_head(data)?;
    if kind != FOUND {
        return Err(Bad("answer"));
    }
    let n = r.get(4)?;
    (0..n).map(|_| Ok((read_addr(&mut r)?, Info::read(&mut r)?))).collect::<Got<_>>().map(Answer::Games)
}

#[cfg(test)]
mod tests;

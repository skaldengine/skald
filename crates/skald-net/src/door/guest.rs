//! Der Gast: klopft an, meldet sich, kommt nach einer Unterbrechung von selbst zurück.
use super::{
    greet::{ACCEPT, COOKIE, Knock, No, REFUSE, VERSION, knock, read_head},
    host::News,
    tidy,
};
use crate::{
    bits::{Reader, Writer},
    conn::{CONTROL, Conn, DATA, MOST, SILENCE},
    directory::Meeting,
    line::{Line, MS, SEC, Time},
    secret::{Key, begin, random},
};
use std::net::SocketAddr;

/// Wohin und als wer
#[derive(Clone)]
pub struct Wish {
    pub to: SocketAddr,
    /// Schlüssel des Servers, falls man ihn kennt. Sonst gilt der, der sich zuerst meldet
    pub key: Option<Key>,
    pub password: Key,
    pub game: u64,
    pub version: u64,
    pub name: String,
    pub token: String,
    /// Bytes je Sekunde zum Server
    pub rate: f64,
    pub grace: Time,
    /// Verzeichnis, das den Server bitten kann, von sich aus zu winken
    pub meet: Option<SocketAddr>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    /// Noch niemand hat geantwortet
    Knocking,
    /// Verbunden, wartet auf einen Platz
    Entering,
    /// Mitspieler auf diesem Platz
    In(usize),
    Over(String),
}
pub struct Guest {
    pub wish: Wish,
    pub phase: Phase,
    nonce: u64,
    cookie: [u8; 16],
    noise: Option<snow::HandshakeState>,
    first: Vec<u8>,
    conn: Option<Conn>,
    /// Geheimnis des Platzes, um ihn wiederzubekommen
    back: Vec<u8>,
    seat: Option<usize>,
    /// Seit wann er ohne Platz ist
    begun: Time,
    next: Time,
    tries: u32,
    /// Antworten, die sich nicht entschlüsseln ließen
    odd: u32,
    pub news: Vec<News>,
    meeting: Meeting,
}
/// So lange klopft man, ohne je drin gewesen zu sein
const PATIENCE: Time = 8 * SEC;

impl Guest {
    pub fn new(wish: Wish, now: Time) -> Self {
        let mut g = Self {
            wish,
            phase: Phase::Knocking,
            nonce: 0,
            cookie: [0; 16],
            noise: None,
            first: vec![],
            conn: None,
            back: vec![],
            seat: None,
            begun: now,
            next: 0,
            tries: 0,
            odd: 0,
            news: vec![],
            meeting: Meeting::default(),
        };
        g.again();
        g
    }
    /// Von vorn anklopfen
    fn again(&mut self) {
        (self.nonce, self.cookie) = (u64::from_le_bytes(random()), [0; 16]);
        (self.next, self.tries, self.conn) = (0, 0, None);
        self.phase = Phase::Knocking;
        let mut b = [0; 256];
        self.noise = begin(&self.wish.game.to_le_bytes(), &self.wish.password, None).ok();
        let n = self.noise.as_mut().and_then(|h| h.write_message(&[], &mut b).ok()).unwrap_or(0);
        self.first = b[..n].to_vec();
    }
    pub fn pump(&mut self, line: &mut dyn Line, now: Time) {
        let mut buf = [0; 2048];
        for _ in 0..4096 {
            let Some((n, from)) = line.recv(&mut buf) else { break };
            self.take(&buf[..n], from, now);
        }
        self.tend(now);
    }
    pub fn take(&mut self, data: &[u8], from: SocketAddr, now: Time) {
        if Some(from) == self.wish.meet {
            self.meeting.take(data);
            return;
        }
        if from != self.wish.to {
            return;
        }
        match data.first() {
            Some(&DATA) => drop(self.conn.as_mut().map(|c| c.receive(data, now))),
            Some(&(COOKIE | ACCEPT | REFUSE)) if self.phase == Phase::Knocking => drop(self.answer(data, now)),
            _ => {}
        }
    }
    fn answer(&mut self, data: &[u8], now: Time) -> Option<()> {
        let (kind, _, nonce, mut r) = read_head(data).ok()?;
        if nonce != self.nonce {
            return None;
        }
        match kind {
            COOKIE => {
                self.cookie = r.bytes(16).ok()?.try_into().ok()?;
                self.next = 0;
            }
            REFUSE => self.phase = Phase::Over(No::text(r.get(8).ok()?).into()),
            _ => {
                let m = r.blob(300).ok()?;
                let mut h = self.noise.take()?;
                if h.read_message(&m, &mut [0; 256]).is_err() {
                    // Nach einem Fehler ist der Handschlag verdorben, es braucht einen neuen
                    self.odd += 1;
                    self.again();
                    if self.odd >= 3 {
                        self.phase = Phase::Over("the password is wrong".into());
                    }
                    return None;
                }
                let key: Key = h.get_remote_static()?.try_into().ok()?;
                if self.wish.key.is_some_and(|k| k != key) {
                    self.phase = Phase::Over("the server has another key than expected".into());
                    return None;
                }
                self.wish.key = Some(key);
                let mut c = Conn::new(h.into_stateless_transport_mode().ok()?, now, self.wish.rate);
                let mut w = Writer::new();
                w.long(self.wish.version);
                w.text(&tidy(&self.wish.name));
                w.text(&self.wish.token);
                w.blob(&self.back);
                c.write(CONTROL, &w.done());
                (self.conn, self.phase, self.odd) = (Some(c), Phase::Entering, 0);
            }
        }
        Some(())
    }
    pub fn tend(&mut self, now: Time) {
        let limit = if self.seat.is_some() { self.wish.grace } else { PATIENCE };
        let late = now.saturating_sub(self.begun) > limit;
        let end = match self.phase {
            Phase::Knocking | Phase::Entering if late && self.seat.is_some() => "timeout",
            Phase::Knocking if late => "nobody answers at this address",
            Phase::Entering if late => "the server answers but gives no seat",
            _ => "",
        };
        if !end.is_empty() {
            self.phase = Phase::Over(end.into());
        }
        let Some(c) = &mut self.conn else { return };
        if !c.read(MOST) {
            self.phase = Phase::Over("the server sent something that cannot be read".into());
        }
        for (stream, data) in std::mem::take(&mut c.letters) {
            if stream != CONTROL {
                self.news.push(News::Letter { seat: 0, stream, data });
                continue;
            }
            let mut r = Reader::new(&data);
            if let (Ok(k), Ok(b), Ok(again)) = (r.get(8), r.bytes(16), r.bit()) {
                (self.phase, self.seat, self.back) = (Phase::In(k as usize), Some(k as usize), b);
                self.news.push(News::Joined { seat: k as usize, again });
            }
        }
        self.news.extend(c.cards.drain(..).map(|data| News::Card { seat: 0, data }));
        if let Some(why) = c.closed.take() {
            self.phase = Phase::Over(why);
        } else if c.is_dead(now, SILENCE / 2) && !matches!(self.phase, Phase::Over(_)) {
            if matches!(self.phase, Phase::In(_)) {
                self.news.push(News::Lost { seat: self.seat.unwrap_or(0) });
                self.begun = now;
            }
            self.again();
        }
    }
    pub fn flush(&mut self, line: &mut dyn Line, now: Time) {
        if self.phase == Phase::Knocking && now >= self.next {
            let k = Knock {
                version: VERSION,
                game: self.wish.game,
                nonce: self.nonce,
                cookie: self.cookie,
                noise: self.first.clone(),
            };
            line.send(self.wish.to, &knock(&k));
            if let Some(m) = self.wish.meet.filter(|_| self.tries > 0) {
                line.send(m, &self.meeting.ask(self.wish.to));
            }
            self.tries += 1;
            self.next = now + ((150 * MS) << self.tries.min(3)).min(SEC);
        }
        if let Some(c) = &mut self.conn {
            c.flush(line, self.wish.to, now);
        }
    }
    pub fn leave(&mut self, line: &mut dyn Line, now: Time) {
        if let Some(c) = &mut self.conn {
            c.close("left");
            c.flush(line, self.wish.to, now);
        }
        self.phase = Phase::Over("left".into());
        self.conn = None;
    }
    pub fn conn(&mut self) -> Option<&mut Conn> {
        self.conn.as_mut()
    }
}

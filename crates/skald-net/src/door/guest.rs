use super::{
    LEFT, RESTART, Wish,
    folk::shown,
    greet::{ACCEPT, COOKIE, KNOCK, Knock, No, REFUSE, VERSION, knock, read_head},
    host::News,
    packs, tidy,
};
use crate::{
    bits::{Reader, Writer},
    conn::{CONTROL, Conn, DATA, MOST, SILENCE},
    directory::Meeting,
    line::{Line, MS, SEC, Time},
    relay::HOST,
    secret::{Key, begin, handed, mix, random},
};
use std::net::SocketAddr;

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Knocking,
    Entering,
    In(usize),
    Over(String),
}
pub struct Guest {
    pub wish: Wish,
    pub phase: Phase,
    nonce: u64,
    cookies: [[u8; 16]; 2],
    noise: Option<snow::HandshakeState>,
    first: Vec<u8>,
    conn: Option<Conn>,
    back: Vec<u8>,
    seat: Option<usize>,
    begun: Time,
    next: Time,
    tries: u32,
    odd: u32,
    pub news: Vec<News>,
    meeting: Meeting,
    pub peers: Vec<SocketAddr>,
    pub called: bool,
}
const PATIENCE: Time = 8 * SEC;

impl Guest {
    pub fn new(wish: Wish, now: Time) -> Self {
        let mut g = Self {
            wish,
            phase: Phase::Knocking,
            nonce: 0,
            cookies: [[0; 16]; 2],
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
            peers: vec![],
            called: false,
        };
        g.again();
        g
    }
    fn again(&mut self) {
        (self.nonce, self.cookies) = (u64::from_le_bytes(random()), [[0; 16]; 2]);
        (self.next, self.tries, self.conn, self.called) = (0, 0, None, false);
        self.phase = Phase::Knocking;
        let mut b = [0; 256];
        let psk = self.wish.room.map_or(self.wish.password, |r| mix(&self.wish.password, &r));
        self.noise = begin(&self.wish.game.to_le_bytes(), &psk, None).ok();
        let n = self.noise.as_mut().and_then(|h| h.write_message(&[], &mut b).ok()).unwrap_or(0);
        self.first = b[..n].to_vec();
    }
    pub fn pump(&mut self, line: &mut dyn Line, now: Time) {
        line.tend(now);
        let mut buf = [0; 2048];
        for _ in 0..4096 {
            let Some((n, from)) = line.recv(&mut buf) else { break };
            self.take(&buf[..n], from, now);
        }
        self.tend(now);
        if self.seat.is_none()
            && let Some(r) = line.room()
            && let Some(why) = r.fault().filter(|_| r.is_refused() || matches!(self.phase, Phase::Over(_)))
            && self.conn.is_none()
        {
            self.phase = Phase::Over(why.into());
        }
    }
    pub fn take(&mut self, data: &[u8], from: SocketAddr, now: Time) {
        if Some(from) == self.wish.meet {
            self.meeting.take(data);
            return;
        }
        if self.conn.is_none() && data.first() == Some(&KNOCK) && self.peers.contains(&from) {
            self.called = true;
            return;
        }
        if from != self.wish.to && self.heir().is_none_or(|h| h.0 != from) {
            return;
        }
        match data.first() {
            Some(&DATA) => drop(self.conn.as_mut().map(|c| c.receive(data, now))),
            Some(&(COOKIE | ACCEPT | REFUSE)) if self.phase == Phase::Knocking => drop(self.answer(data, from, now)),
            _ => {}
        }
    }
    fn heir(&self) -> Option<(SocketAddr, Key)> {
        self.wish.heir.filter(|_| self.seat.is_some() && self.conn.is_none())
    }
    fn follow(&mut self, to: SocketAddr, key: Key) {
        if let Ok(b) = <[u8; 16]>::try_from(&self.back[..]) {
            self.back = handed(&b, &key).to_vec();
        }
        (self.wish.to, self.wish.key) = (to, Some(key));
    }
    fn answer(&mut self, data: &[u8], from: SocketAddr, now: Time) -> Option<()> {
        let (kind, _, nonce, mut r) = read_head(data).ok()?;
        if nonce != self.nonce {
            return None;
        }
        match kind {
            COOKIE => {
                self.cookies[(from != self.wish.to) as usize] = r.bytes(16).ok()?.try_into().ok()?;
                self.next = 0;
            }
            REFUSE if from != self.wish.to => {}
            REFUSE => self.phase = Phase::Over(No::text(r.get(8).ok()?).into()),
            _ => {
                let m = r.blob(300).ok()?;
                let mut h = self.noise.take()?;
                let mut said = [0; 256];
                let Ok(len) = h.read_message(&m, &mut said) else {
                    self.odd += 1;
                    self.again();
                    if self.odd >= 3 {
                        self.phase = Phase::Over("the password is wrong".into());
                    }
                    return None;
                };
                let key: Key = h.get_remote_static()?.try_into().ok()?;
                if let Some((to, k)) = self.heir().filter(|h| h.0 == from && h.0 != self.wish.to) {
                    if k != key {
                        self.again();
                        return None;
                    }
                    self.wish.heir = None;
                    self.follow(to, k);
                }
                if self.wish.key.is_some_and(|k| k != key) {
                    self.phase = Phase::Over("the server has another key than expected".into());
                    return None;
                }
                self.wish.key = Some(key);
                if let Some(k) = self.wish.known.iter().find(|k| k.0 == key).filter(|_| self.back.is_empty()) {
                    self.back = k.1.to_vec();
                }
                let mut c = Conn::new(h.into_stateless_transport_mode().ok()?, now, self.wish.rate);
                let mut w = Writer::new();
                w.long(self.wish.version);
                w.text(&tidy(&self.wish.name));
                w.text(&self.wish.token);
                w.blob(&self.back);
                w.bit(self.wish.watch);
                let asks = said[..len].first() == Some(&1);
                let own = self.wish.own.filter(|_| asks).map(|own| shown(&own, &key));
                w.blob(own.as_ref().map_or(&[][..], |k| &k[..]));
                packs::write(&mut w, &self.wish.packs);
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
            if why == RESTART && self.seat.is_some() {
                self.begun = now;
                self.news.push(News::Lost { seat: self.seat.unwrap_or(0) });
                return self.again();
            }
            let Some((to, key)) = self.wish.heir.take().filter(|_| why == LEFT && self.seat.is_some()) else {
                self.phase = Phase::Over(why);
                return;
            };
            self.follow(to, key);
            self.begun = now;
            self.news.push(News::Lost { seat: self.seat.unwrap_or(0) });
            self.again();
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
            if self.wish.to == HOST
                && self.wish.heir.is_none()
                && let Some(r) = line.room()
            {
                r.seek_host();
            }
            let k = Knock {
                version: VERSION,
                game: self.wish.game,
                nonce: self.nonce,
                cookie: self.cookies[0],
                noise: self.first.clone(),
            };
            line.send(self.wish.to, &knock(&k));
            if let Some((to, _)) = self.heir() {
                line.send(to, &knock(&Knock { cookie: self.cookies[1], ..k }));
            }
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
    pub fn who(&self) -> Option<[u8; 16]> {
        Some(super::folk::person(&self.wish.own?, &self.wish.key?))
    }
    pub fn leave(&mut self, line: &mut dyn Line, now: Time) {
        if let Some(c) = &mut self.conn {
            c.close("left");
            c.flush(line, self.wish.to, now);
        }
        self.phase = Phase::Over("left".into());
        self.conn = None;
    }
    pub fn memory(&self) -> Option<(Key, [u8; 16])> {
        Some((self.wish.key.filter(|_| self.seat.is_some())?, self.back[..].try_into().ok()?))
    }
    pub fn conn(&mut self) -> Option<&mut Conn> {
        self.conn.as_mut()
    }
}

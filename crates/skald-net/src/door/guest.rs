//! Der Gast: klopft an, meldet sich, kommt nach einer Unterbrechung von selbst zurück.
use super::{
    LEFT, RESTART, Wish,
    folk::shown,
    greet::{ACCEPT, COOKIE, KNOCK, Knock, No, REFUSE, VERSION, knock, read_head},
    host::News,
    password::with_room,
    tidy,
};
use crate::{
    bits::{Reader, Writer},
    conn::{CONTROL, Conn, DATA, MOST, SILENCE},
    directory::Meeting,
    line::{Line, MS, SEC, Time},
    relay::HOST,
    secret::{Key, begin, random},
};
use std::net::SocketAddr;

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
    /// Vom Server und von seinem Nachfolger, mit ihren Schlüsseln
    cookies: [([u8; 16], Key); 2],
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
    /// Adressen der anderen, wenn dieser hier der Nachfolger ist
    pub peers: Vec<SocketAddr>,
    /// Einer davon sucht den Nachfolger, und auch von hier ist der Server nicht zu erreichen
    pub called: bool,
}
/// So lange klopft man, ohne je drin gewesen zu sein
const PATIENCE: Time = 8 * SEC;
const OTHER_KEY: &str = "the server has another key than expected";

impl Guest {
    pub fn new(wish: Wish, now: Time) -> Self {
        let mut g = Self {
            wish,
            phase: Phase::Knocking,
            nonce: 0,
            cookies: Default::default(),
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
    /// Von vorn anklopfen
    fn again(&mut self) {
        (self.nonce, self.cookies) = (u64::from_le_bytes(random()), Default::default());
        (self.next, self.tries, self.conn, self.called) = (0, 0, None, false);
        self.phase = Phase::Knocking;
        let mut b = [0; 256];
        self.noise = begin(&self.wish.game.to_le_bytes(), &[0; 32], None).ok();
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
    /// Der Nachfolger, solange er gefragt ist: Es gab einen Platz, und die Leitung ist weg
    fn heir(&self) -> Option<(SocketAddr, Key)> {
        self.wish.heir.filter(|_| self.seat.is_some() && self.conn.is_none())
    }
    fn answer(&mut self, data: &[u8], from: SocketAddr, now: Time) -> Option<()> {
        let (kind, version, nonce, mut r) = read_head(data).ok()?;
        if nonce != self.nonce {
            return None;
        }
        let who = (from != self.wish.to) as usize;
        match kind {
            COOKIE => {
                self.cookies[who] = (r.bytes(16).ok()?.try_into().ok()?, r.bytes(32).ok()?.try_into().ok()?);
                if who == 0 && self.wish.key.is_some_and(|k| k != self.cookies[0].1) {
                    self.phase = Phase::Over(OTHER_KEY.into());
                }
                self.next = 0;
            }
            // Er ist noch nicht so weit, oder er will nicht
            REFUSE if from != self.wish.to => {}
            REFUSE => self.phase = Phase::Over(No::told(r.get(8).ok()?, version).into()),
            _ => {
                let m = r.blob(300).ok()?;
                let mut h = self.noise.take()?;
                let password = self.wish.password.key(&self.cookies[who].1);
                h.set_psk(2, &with_room(password, self.wish.room)).ok()?;
                let mut said = [0; 256];
                let Ok(len) = h.read_message(&m, &mut said) else {
                    // Nach einem Fehler ist der Handschlag verdorben, es braucht einen neuen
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
                    // Ab jetzt ist er der Server
                    (self.wish.to, self.wish.key, self.wish.heir) = (to, Some(k), None);
                }
                if self.wish.key.is_some_and(|k| k != key) {
                    self.phase = Phase::Over(OTHER_KEY.into());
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
                // Nur wer Leute wiedererkennen will, erfährt etwas, und nur dieser eine Server kann es wiedererkennen
                let asks = said[..len].first() == Some(&1);
                let own = self.wish.own.filter(|_| asks).map(|own| shown(&own, &key));
                w.blob(own.as_ref().map_or(&[][..], |k| &k[..]));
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
                // Gleich ist er wieder da
                self.begun = now;
                self.news.push(News::Lost { seat: self.seat.unwrap_or(0) });
                return self.again();
            }
            let Some((to, key)) = self.wish.heir.take().filter(|_| why == LEFT && self.seat.is_some()) else {
                self.phase = Phase::Over(why);
                return;
            };
            // Er hat sich verabschiedet, es geht beim Nachfolger weiter
            (self.wish.to, self.wish.key, self.begun) = (to, Some(key), now);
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
            // Solange es einen Nachfolger gibt, ist der Gastgeber noch der von vorhin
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
                cookie: self.cookies[0].0,
                noise: self.first.clone(),
            };
            line.send(self.wish.to, &knock(&k));
            if let Some((to, _)) = self.heir() {
                line.send(to, &knock(&Knock { cookie: self.cookies[1].0, ..k }));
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
    /// Unter dieser Nummer kennt ihn ein Server mit einer bleibenden Welt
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
    /// Schlüssel des Servers und Geheimnis des Platzes, für [`Wish::known`]
    pub fn memory(&self) -> Option<(Key, [u8; 16])> {
        Some((self.wish.key.filter(|_| self.seat.is_some())?, self.back[..].try_into().ok()?))
    }
    pub fn conn(&mut self) -> Option<&mut Conn> {
        self.conn.as_mut()
    }
}

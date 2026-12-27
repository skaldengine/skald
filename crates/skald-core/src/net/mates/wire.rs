use super::{
    super::{
        Net, Role,
        letters::{Letter, SAY, SORT, STATE, mark},
        own::Own,
        port,
        rest::forget_cards,
        rules::Rules,
    },
    MATES, Mate, Mates,
};
use crate::world::World;
use anyhow::{Result, bail};
use skald_net::{
    bits::{Reader, Writer},
    conn::TALK,
    door::{Guest, LEFT, News, Phase, Wish, own_of},
    line::{Line, MS, Time},
    share::{Value, write_presses},
};

type Said = (u32, usize, Vec<Value>);

pub struct Wire {
    door: Guest,
    line: Box<dyn Line>,
    pub own: Own,
    next: Option<(u64, u8)>,
    here: Option<(u64, u8)>,
    sent: Time,
}
impl Wire {
    pub fn hang_up(&mut self, now: Time) {
        self.door.leave(&mut *self.line, now);
    }
    pub fn seat(&self) -> Option<usize> {
        if let Phase::In(k) = self.door.phase { Some(k) } else { None }
    }
    fn card(&mut self, data: &[u8], rules: &Rules) -> Option<Said> {
        let (kind, data) = data.split_last()?;
        if self.here.is_none_or(|h| h.1 & 63 != kind & 63) {
            return None;
        }
        if kind & SORT == SAY {
            let Ok(Letter::Say { message, at, args }) = Letter::read(data, rules) else { return None };
            return Some((at, message, args));
        }
        if kind & SORT == STATE {
            let mut r = Reader::new(data);
            let tick = r.get(32).ok()?;
            let mine = r.blob(1 << 16).ok()?;
            if self.own.pin.as_ref().is_none_or(|p| p.0 < tick) {
                self.own.pin = Some((tick, Some(mine)));
            }
        }
        None
    }
}
impl Mates {
    pub(in crate::net) fn rest(&mut self, now: Time) {
        for w in self.list.values_mut().filter_map(|m| m.wire.as_mut()) {
            w.door.pump(&mut *w.line, now);
            forget_cards(&mut w.door.news);
            w.door.flush(&mut *w.line, now);
        }
    }
}
pub(in crate::net) fn inputs(w: &World, view: usize, own: &Own, epoch: u8) -> Vec<u8> {
    let mut b = Writer::new();
    w.eye_of(view).pos.to_array().iter().for_each(|v| b.signed(v.clamp(-1e6, 1e6).round() as i32));
    write_presses(&mut b, &own.open);
    let mut b = b.done();
    b.push(mark(STATE, epoch));
    b
}
impl Net {
    fn wire(&self, n: usize, m: &Mate) -> Result<Wire> {
        let Role::Follow(f) = &self.role else { bail!("there is no server") };
        let to = &f.door.wish;
        let line: Box<dyn Line> = match &self.mates.lines {
            Some(l) => l(n),
            None if self.is_simulated() => bail!("this simulated game has no line for one more"),
            None => port::any(to.to.ip().is_loopback())?,
        };
        let line = f.line.beside(line);
        let own = to.own.map(|k| own_of(&k, n));
        let wish = Wish { name: m.name.clone(), token: m.token.clone(), known: vec![], own, ..to.clone() };
        let door = Guest::new(wish, self.now);
        Ok(Wire { door, line, own: Own::default(), next: None, here: None, sent: 0 })
    }
    pub(in crate::net) fn hear_mates(&mut self) {
        if self.mates.list.is_empty() || !matches!(&self.role, Role::Follow(f) if f.here.is_some()) {
            return;
        }
        for n in 1..=MATES {
            let Some(m) = self.mates.list.get(&n).filter(|m| m.wire.is_none()) else { continue };
            match self.wire(n, m) {
                Ok(w) => {
                    if let Some(m) = self.mates.list.get_mut(&n) {
                        m.wire = Some(Box::new(w));
                    }
                }
                Err(e) => return self.deny(n, format!("{e:#}")),
            }
        }
        for n in 1..=MATES {
            if let Some(why) = self.hear_mate(n) {
                self.deny(n, why);
            }
        }
    }
    fn hear_mate(&mut self, n: usize) -> Option<String> {
        let (now, seats) = (self.now, self.rules.seats());
        let f = self.role.follow()?;
        let m = self.mates.list.get_mut(&n)?;
        let w = m.wire.as_mut()?;
        w.door.pump(&mut *w.line, now);
        for news in std::mem::take(&mut w.door.news) {
            let said = match news {
                News::Joined { seat, .. } => {
                    m.seat = Some(seat).filter(|k| *k < seats);
                    (w.next, w.here) = (None, None);
                    None
                }
                News::Letter { data, stream: TALK, .. } => match Letter::read(&data, &self.rules) {
                    Ok(Letter::Begin { session, epoch, .. }) => {
                        (w.next, w.here) = (Some((session, epoch)), None);
                        None
                    }
                    Ok(Letter::Heir(h)) => {
                        w.door.wish.heir = h.filter(|_| !f.succeeds).map(|h| (h.at, h.key));
                        None
                    }
                    Ok(Letter::Say { message, at, args }) => Some((at, message, args)),
                    _ => None,
                },
                News::Card { data, .. } => w.card(&data, &self.rules),
                _ => None,
            };
            if let (Some((at, message, args)), true) = (said, m.seat.is_some()) {
                f.hold(at, now, m.seat, message, args);
            }
        }
        if w.here.is_none()
            && let (Some(next), Some((_, secret))) = (w.next.filter(|n| Some(*n) == f.here), f.door.memory())
            && let Some(c) = w.door.conn()
        {
            c.write(TALK, &Letter::With(secret).write(&self.rules));
            c.write(TALK, &Letter::Ready { epoch: next.1 }.write(&self.rules));
            w.here = Some(next);
            w.own.reset();
        }
        match &w.door.phase {
            Phase::Over(why) if why != LEFT => Some(why.clone()),
            _ => None,
        }
    }
    pub(in crate::net) fn seat_mates(&mut self) {
        self.mates.list.values_mut().for_each(|m| m.seat = m.wire.as_ref().and_then(|w| w.seat()));
    }
    pub(in crate::net) fn refresh_mates(&mut self) {
        self.mates.list.values_mut().filter_map(|m| m.wire.as_mut()).for_each(|w| w.own.reset());
        self.mates.left.clear();
    }
    pub(in crate::net) fn send_mates(&mut self, w: &World) {
        let now = self.now;
        for m in self.mates.list.values_mut() {
            let Some(l) = &mut m.wire else { continue };
            if let (Some((_, epoch)), true) = (l.here, now.saturating_sub(l.sent) >= 15 * MS)
                && let Some(c) = l.door.conn()
            {
                l.sent = now;
                c.card(None, inputs(w, m.hands.view, &l.own, epoch));
            }
            l.door.flush(&mut *l.line, now);
        }
    }
    pub(in crate::net) fn hang_up_mates(&mut self) {
        let now = self.now;
        self.mates.list.values_mut().filter_map(|m| m.wire.take()).for_each(|mut w| w.hang_up(now));
    }
    pub(in crate::net) fn write_for(&mut self, k: usize, reliable: bool, mut b: Vec<u8>) {
        let Some(m) = self.mates.list.values_mut().find(|m| m.seat == Some(k)) else { return };
        let Some(w) = &mut m.wire else { return };
        let (Some((_, epoch)), Some(c)) = (w.here, w.door.conn()) else { return };
        if reliable {
            c.write(TALK, &b);
        } else {
            b.push(mark(SAY, epoch));
            c.card(None, b);
        }
    }
}

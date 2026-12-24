//! Post im Modell `rollback`: hereinlassen, die ganze Runde schicken, Eingaben tauschen, Stände vergleichen.
use super::{
    super::{
        Deed, Net,
        follow::plain,
        letters::{Letter, STATE, mark},
    },
    CHECK, Coming, Round, Way,
    facts::{self, sum},
};
use crate::world::World;
use skald_net::{
    bits::{Reader, Writer},
    conn::TALK,
    door::{Guest, Host, News, Phase},
    line::{Line, MS, Time},
    relay::Bridge,
};

/// Öfter fängt niemand wegen eines Unterschieds dieselbe Runde von vorn an
const TRIES: u32 = 3;

impl Round {
    pub fn open(&mut self, way: Way, line: Box<dyn Line>) {
        (self.way, self.line, self.coming) = (way, Some(line), None);
    }
    pub fn close(&mut self, why: &str, now: Time) {
        if let Some(l) = &mut self.line {
            match &mut self.way {
                Way::Host(d) => d.close(why, &mut **l, now),
                Way::Guest(d) => d.leave(&mut **l, now),
                Way::Alone => {}
            }
        }
        (self.way, self.line, self.coming, self.here) = (Way::Alone, None, None, false);
        self.roll.lead();
    }
    /// Nur beim Gastgeber geschieht etwas. Alle anderen erfahren es mit den Eingaben
    pub fn kick(&mut self, k: usize, why: &str, now: Time) {
        if let (Way::Host(d), Some(l)) = (&mut self.way, &mut self.line) {
            d.kick(k, &format!("kicked: {why}"), &mut **l, now);
        }
    }
    pub fn host(&mut self) -> Option<&mut Host> {
        if let Way::Host(d) = &mut self.way { Some(d) } else { None }
    }
    pub fn guest(&self) -> Option<&Guest> {
        if let Way::Guest(d) = &self.way { Some(d) } else { None }
    }
    pub fn port(&self) -> Option<u16> {
        self.line.as_ref()?.port()
    }
    pub fn room(&mut self) -> Option<&mut Bridge> {
        self.line.as_mut()?.room()
    }
    /// Neuester Stand, an dem sich nichts mehr ändert: Schritt und Summe
    fn settled(&self) -> Option<(u32, u64)> {
        let s = self.sums.range(..=self.roll.sure()).next_back()?;
        Some((*s.0, sum(s.1)))
    }
}
impl Net {
    fn round_letter(&mut self, k: usize) {
        let scene = self.scene.clone();
        let Some(r) = self.role.roll() else { return };
        let (to, data) = r.roll.write_round();
        let (session, epoch, seed, store) = (r.session, r.epoch, r.seed, r.store.clone());
        let b = Letter::Round { session, epoch, scene, seed, store, to, data }.write(&self.rules);
        if let Some(c) = r.host().and_then(|d| d.conn(k))
            && !c.write(TALK, &b)
        {
            c.close("the round is too long to send");
        }
    }
    pub(super) fn begin_round_all(&mut self) {
        let me = self.me;
        let taken: Vec<_> = self.role.roll().and_then(|r| r.host()).map(|d| d.taken().collect()).unwrap_or_default();
        taken.into_iter().filter(|k| Some(*k) != me).for_each(|k| self.round_letter(k));
    }
    pub(super) fn round_ready(&mut self) {
        let Some(r) = self.role.roll() else { return };
        let b = Letter::Ready { epoch: r.epoch }.write(&self.rules);
        if let Way::Guest(d) = &mut r.way
            && let Some(c) = d.conn()
        {
            c.write(TALK, &b);
        }
    }
    /// Post lesen, vor allen Schritten eines Bildes
    pub fn hear_round(&mut self, w: &World) {
        self.clock();
        self.look();
        let now = self.now;
        let Some(r) = self.role.roll() else { return };
        let Some(line) = &mut r.line else { return };
        let news = match &mut r.way {
            Way::Alone => return,
            Way::Host(d) => {
                d.pump(&mut **line, now);
                std::mem::take(&mut d.news)
            }
            Way::Guest(d) => {
                d.pump(&mut **line, now);
                std::mem::take(&mut d.news)
            }
        };
        let host = matches!(r.way, Way::Host(_));
        for n in news {
            if host { self.host_news(n) } else { self.guest_news(n, w) }
        }
        let Some(r) = self.role.roll() else { return };
        if let Way::Guest(d) = &r.way
            && let Phase::Over(why) = d.phase.clone()
        {
            r.close("", now);
            self.memory.hold(None);
            self.deeds.push(Deed::Closed(why));
        }
    }
    fn host_news(&mut self, n: News) {
        let Some(r) = self.role.roll() else { return };
        match n {
            News::Joined { seat, .. } => self.round_letter(seat),
            News::Lost { seat } => r.roll.quiet(seat),
            News::Left { seat, .. } => {
                if r.sits(seat) {
                    r.roll.seat(seat, false, b"");
                }
            }
            News::Letter { seat, stream: TALK, data } => match Letter::read(&data, &self.rules) {
                Ok(Letter::Ready { epoch }) if epoch == r.epoch => {
                    r.told[seat] = false;
                    let name = r.host().and_then(|d| d.name(seat)).unwrap_or("Player").to_string();
                    if r.sits(seat) {
                        r.roll.back(seat)
                    } else {
                        r.roll.seat(seat, true, name.as_bytes())
                    }
                    self.fault(seat, 2.0);
                }
                Ok(Letter::Ready { .. }) => self.fault(seat, 1.0),
                _ => self.fault(seat, 20.0),
            },
            News::Letter { seat, .. } => self.fault(seat, 20.0),
            News::Card { seat, data } => {
                let Some((kind, body)) = data.split_last() else { return };
                if *kind != mark(STATE, r.epoch) || r.roll.is_away(seat) {
                    return;
                }
                if self.guest_card(seat, body).is_none() {
                    self.fault(seat, 10.0);
                }
            }
        }
    }
    fn fault(&mut self, k: usize, weight: f32) {
        let now = self.now;
        let Some(r) = self.role.roll() else { return };
        if let (Way::Host(d), Some(l)) = (&mut r.way, &mut r.line)
            && d.strike(k, weight)
        {
            d.kick(k, "kicked: too much that makes no sense", &mut **l, now);
        }
    }
    fn guest_card(&mut self, k: usize, data: &[u8]) -> Option<()> {
        let r = self.role.roll()?;
        let mut b = Reader::new(data);
        let (step, theirs) = (b.get(32).ok()?, b.long().ok()?);
        r.roll.read_guest(k, &mut b).ok()?;
        let sure = r.roll.sure();
        if let Some(mine) = r.sums.get(&step).filter(|_| step <= sure && step > 0 && !r.told[k])
            && sum(mine) != theirs
        {
            r.told[k] = true;
            let b = Letter::Facts { step, all: mine.clone() }.write(&self.rules);
            r.host().and_then(|d| d.conn(k)).map(|c| c.write(TALK, &b));
            // Bis er neu gerechnet hat, steht seine Figur still
            r.roll.quiet(k);
        }
        Some(())
    }
    fn guest_news(&mut self, n: News, w: &World) {
        let (now, rate) = (self.now, self.rules.desc.tick as f64);
        let seats = self.players.len();
        let Some(r) = self.role.roll() else { return };
        match n {
            News::Joined { seat, .. } => {
                r.seat = seat.min(seats - 1);
                self.memory.hold(r.guest().and_then(Guest::memory));
            }
            News::Letter { stream: TALK, data, .. } => match Letter::read(&data, &self.rules) {
                Ok(Letter::Round { session, epoch, scene, seed, store, to, data }) if plain(&scene) => {
                    if r.here && (r.session, r.epoch) == (session, epoch) && r.roll.me == Some(r.seat) {
                        // Nur die Leitung war weg. Auf einem anderen Platz rechnet er die Runde von vorn
                        return self.round_ready();
                    }
                    let store = serde_json::from_str(&store).unwrap_or_default();
                    r.coming = Some(Coming { session, epoch, scene, seed, store, to, data });
                }
                Ok(Letter::Facts { step, all }) => self.desync(step, &all, w),
                _ => {}
            },
            News::Card { data, .. } if r.here => {
                let Some((kind, body)) = data.split_last() else { return };
                let rtt = if let Way::Guest(d) = &mut r.way { d.conn().map_or(0, |c| c.rtt()) } else { 0 };
                if *kind == mark(STATE, r.epoch) {
                    let _ = r.roll.read_host(&mut Reader::new(body), now, rtt, rate);
                }
            }
            _ => {}
        }
    }
    /// Der Gastgeber rechnet anders: sagen, was verschieden ist, und die Runde noch einmal von vorn rechnen
    fn desync(&mut self, step: u32, theirs: &[facts::Fact], w: &World) {
        let Some(r) = self.role.roll() else { return };
        (r.desyncs, r.tries) = (r.desyncs + 1, r.tries + 1);
        let (tries, mine) = (r.tries, r.sums.get(&step).cloned().unwrap_or_default());
        let what = self.differs(w, &mine, theirs);
        log::warn!("net: this game and the host differ at step {step}: {what}");
        let now = self.now;
        let Some(r) = self.role.roll() else { return };
        r.fault = Some(format!("step {step}: {what}"));
        if tries > TRIES {
            r.close("", now);
            let why = format!("this computer does not compute the same as the host: {what}");
            return self.deeds.push(Deed::Closed(why));
        }
        self.round_again();
    }
    /// Gast: die Runde von ihrem Anfang bis jetzt noch einmal rechnen
    pub fn round_again(&mut self) {
        let scene = self.scene.clone();
        let Some(r) = self.role.roll().filter(|r| r.is_guest() && r.here) else { return };
        let (to, data) = r.roll.write_round();
        let store = serde_json::from_str(&r.store).unwrap_or_default();
        r.coming = Some(Coming { session: r.session, epoch: r.epoch, scene, seed: r.seed, store, to, data });
    }
    /// Post verschicken, nach allen Schritten eines Bildes
    pub fn send_round(&mut self) {
        let now = self.now;
        let Some(r) = self.role.roll() else { return };
        let due = now.saturating_sub(r.sent) >= 15 * MS;
        let check = r.settled().filter(|s| s.0 >= CHECK).unwrap_or((0, 0));
        let kind = mark(STATE, r.epoch);
        let Some(line) = &mut r.line else { return };
        if due {
            r.sent = now;
        }
        match &mut r.way {
            Way::Alone => {}
            Way::Host(d) => {
                if due {
                    for k in 0..r.roll.tracks.len() {
                        let mut b = Writer::new();
                        if r.roll.is_away(k) || r.roll.write_host(k, &mut b).is_none() {
                            continue;
                        }
                        let mut b = b.done();
                        b.push(kind);
                        if let Some(c) = d.conn(k) {
                            c.card(None, b);
                        }
                    }
                }
                let n = self.players.iter().flatten().filter(|p| !p.bot).count();
                if let Some(i) = &mut d.info {
                    i.players = n as u8;
                    if i.scene != self.scene {
                        i.scene.clone_from(&self.scene);
                    }
                }
                d.flush(&mut **line, now);
            }
            Way::Guest(d) => {
                if due
                    && r.here
                    && let Some(c) = d.conn()
                {
                    let mut b = Writer::new();
                    b.put(check.0, 32);
                    b.long(check.1);
                    r.roll.write_guest(&mut b);
                    let mut b = b.done();
                    b.push(kind);
                    c.card(None, b);
                }
                d.flush(&mut **line, now);
            }
        }
    }
}

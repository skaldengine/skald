//! Beim Mitspieler: Der Spiegel wird zur Welt. Andere stehen dort, wo sie vor einem Augenblick waren, dafür geht alles
//! gleichmäßig.
mod marks;
mod show;
mod stand;

pub use stand::weigh;

use super::{
    Deed, FINE, Net, Player, Role,
    letters::{Hurt, Letter, SAY, STATE, mark},
    moment::moment,
    own::{Own, Pin},
    stage::{Name, led},
    walk::Settled,
};
use crate::{scene::EntityDesc, world::World};
use skald_net::{
    bits::{Reader, Writer},
    conn::TALK,
    door::{Guest as Door, News, Phase},
    line::{Line, MS, SEC, Time},
    share::{Clock, Mirror, Press, Value, write_presses},
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub struct Follow {
    pub door: Door,
    pub line: Box<dyn Line>,
    pub mirror: Mirror,
    pub clock: Clock,
    /// Beschreibungen, wie der Server sie schickte
    pub kinds: Vec<Option<EntityDesc>>,
    /// Lauf und Szene des Servers, die hier gerade gelten
    pub here: Option<(u64, u8)>,
    /// Was er spielt, solange es hier noch lädt
    next: Option<(u64, u8, String)>,
    seat: usize,
    /// Noch nicht hingestellt: Die Beschreibung fehlt
    waiting: BTreeSet<u16>,
    /// Aus einer Zone, die hier gerade nicht da ist
    away: BTreeSet<u16>,
    /// Gemeldet und noch nicht in der Welt
    hurts: Vec<Hurt>,
    felled: Vec<u64>,
    /// Alles, was zerbrochen ist
    scars: BTreeMap<Name, Hurt>,
    /// Nachrichten, die von etwas sprechen, das noch nicht da ist
    held: VecDeque<(u32, Time, usize, Vec<Value>)>,
    pub own: Own,
    /// Neuester Stand der eigenen Figur
    pin: Option<(u32, Option<Vec<u8>>)>,
    /// Gezeigter Augenblick in Schritten des Regals
    pub shown: f64,
    sent: Time,
    /// Wann er zuletzt um alles von vorn bat
    asked: Time,
}
impl Follow {
    pub fn new(door: Door, line: Box<dyn Line>, net: &super::rules::Rules) -> Self {
        let mut clock = Clock::new(FINE, net.desc.send as f64);
        clock.fixed = (net.desc.buffer * 1000.0) as Time;
        Self {
            door,
            line,
            mirror: Mirror::new(net.plans.clone(), FINE),
            clock,
            kinds: vec![],
            here: None,
            next: None,
            seat: 0,
            waiting: BTreeSet::new(),
            away: BTreeSet::new(),
            hurts: vec![],
            felled: vec![],
            scars: BTreeMap::new(),
            held: VecDeque::new(),
            own: Own::default(),
            pin: None,
            shown: 0.0,
            sent: 0,
            asked: 0,
        }
    }
    /// Alles, was an der Welt hing, gilt nicht mehr
    pub fn fresh(&mut self) {
        self.mirror.reset();
        self.mirror.came.clear();
        self.mirror.went.clear();
        self.waiting.clear();
        self.away.clear();
        self.hurts.clear();
        self.felled.clear();
        self.scars.clear();
        self.held.clear();
        self.kinds.clear();
        self.own.reset();
        self.clock.reset();
        self.pin = None;
    }
}
impl Net {
    /// Szene, die der Server spielt und die hier noch fehlt
    pub fn wanted(&self) -> Option<&str> {
        match &self.role {
            Role::Follow(f) => f.next.as_ref().map(|n| &n.2[..]),
            _ => None,
        }
    }
    /// Sie steht: Ab jetzt gilt, was der Server sagt
    pub(super) fn arrive(&mut self) {
        let Some(f) = self.role.follow() else { return };
        let Some((session, epoch, _)) = f.next.take_if(|n| n.2 == self.scene) else { return };
        let old = f.here.replace((session, epoch));
        if old.is_none_or(|o| o.0 != session) {
            let (k, name) = (f.seat, f.door.wish.name.clone());
            self.players.iter_mut().for_each(|p| *p = None);
            self.players[k] = Some(Player::new(&name));
            self.me = Some(k);
        }
    }
    /// Post lesen
    pub(super) fn hear_host(&mut self) {
        let now = self.now;
        let Some(f) = self.role.follow() else { return };
        f.door.pump(&mut *f.line, now);
        for n in std::mem::take(&mut f.door.news) {
            match n {
                News::Letter { data, stream: TALK, .. } => {
                    if let Ok(l) = Letter::read(&data, &self.rules) {
                        self.letter(l);
                    }
                }
                News::Card { data, .. } => drop(self.state_card(&data)),
                News::Joined { seat, .. } => {
                    if let Some(f) = self.role.follow() {
                        f.seat = seat.min(self.rules.seats() - 1);
                        self.memory.hold(f.door.memory());
                    }
                }
                _ => {}
            }
        }
        let Some(f) = self.role.follow() else { return };
        if let Phase::Over(why) = f.door.phase.clone() {
            self.memory.hold(None);
            self.deeds.push(Deed::Closed(why));
            self.alone();
        }
    }
    fn letter(&mut self, l: Letter) {
        let now = self.now;
        let Some(f) = self.role.follow() else { return };
        match l {
            Letter::Begin { session, epoch, scene } => {
                if f.here == Some((session, epoch)) {
                    // Nur die Leitung war weg. Der Server schickt alles neu
                    f.kinds.clear();
                    f.mirror.reset();
                    f.clock.reset();
                    f.next = None;
                    self.tell_ready();
                } else if plain(&scene) {
                    f.next = Some((session, epoch, scene));
                }
            }
            Letter::Roster(all) => {
                let old = std::mem::take(&mut self.players);
                self.players = (0..self.rules.seats()).map(|_| None).collect();
                for (k, name, bot, here, ping) in all {
                    let Some(place) = self.players.get_mut(k) else { continue };
                    let was = old.get(k).cloned().flatten().unwrap_or_else(|| Player::new(""));
                    *place = Some(Player { name, bot, here, ping: ping as f32, ..was });
                }
                for (k, was) in old.into_iter().enumerate() {
                    match (was, self.players.get(k).and_then(Option::as_ref)) {
                        (None, Some(p)) => self.deeds.push(Deed::Player(k, true, p.serial)),
                        (Some(p), None) => {
                            self.deeds.push(Deed::Player(k, false, p.serial));
                            self.parted.push((k, p));
                        }
                        _ => {}
                    }
                }
            }
            // Wer neu anfing, bekommt manche noch einmal
            Letter::Kind(n, t) if n as usize == f.kinds.len() => f.kinds.push(led(&t)),
            Letter::Gone(ids) => self.lost.extend(ids),
            Letter::Hurt(h) => f.hurts.push(h),
            Letter::Felled(ids) => f.felled.extend(ids),
            Letter::Say { message, at, args } => f.held.push_back((at, now, message, args)),
            Letter::Able(_) | Letter::Heir(_) | Letter::Will(_) => {}
            Letter::Kind(..) | Letter::Ready { .. } | Letter::Round { .. } | Letter::Facts { .. } => {}
        }
    }
    /// Die Welt steht, ab jetzt will er Stände
    pub(super) fn tell_ready(&mut self) {
        if let Some(f) = self.role.follow()
            && let (Some((_, epoch)), Some(c)) = (f.here, f.door.conn())
        {
            c.write(TALK, &Letter::Ready { epoch }.write(&self.rules));
        }
    }
    fn state_card(&mut self, data: &[u8]) -> Option<()> {
        let now = self.now;
        let f = self.role.follow()?;
        let (kind, data) = data.split_last()?;
        if f.here.is_none_or(|h| h.1 & 63 != kind & 63) {
            return None;
        }
        if kind & SAY != 0 {
            if let Ok(Letter::Say { message, at, args }) = Letter::read(data, &self.rules) {
                f.held.push_back((at, now, message, args));
            }
            return Some(());
        }
        let (tick, mine) = match f.mirror.read(data) {
            Ok(all) => all,
            Err(e) => {
                // Quittiert ist das Paket trotzdem. Was jetzt fehlt, käme nie mehr, also alles noch einmal
                if now.saturating_sub(f.asked) > SEC / 2 {
                    log::warn!("net: a state from the server cannot be read, asking for all of it again: {e}");
                    f.asked = now;
                    f.mirror.reset();
                    f.clock.reset();
                    self.tell_ready();
                }
                return None;
            }
        };
        f.clock.hear(tick, now);
        if let Some(m) = mine
            && f.pin.as_ref().is_none_or(|p| p.0 < tick)
        {
            f.pin = Some((tick, Some(m)));
        }
        Some(())
    }
    /// Stimmt die eigene Figur noch mit dem Server überein? Sonst: welche Eingaben sie neu gehen muss
    pub(super) fn settle(&mut self, w: &mut World) -> Option<(Vec<Press>, Settled)> {
        let me = self.me?;
        let figure = self.players.get(me)?.as_ref()?.figure;
        let f = self.role.follow()?;
        if figure.is_none() {
            f.own.ent = None;
        }
        let mine = f.pin.as_mut()?.1.take()?;
        let mut r = Reader::new(&mine);
        let n = r.get(32).ok()?;
        f.own.last = n;
        if !r.bit().ok()? {
            while f.own.open.front().is_some_and(|o| o.n <= n) {
                f.own.open.pop_front();
            }
            return None;
        }
        let ent = figure?;
        let pin = Pin::read(&mut r, &self.stage, ent).ok()?;
        f.own.settle(w, &mut self.stage, ent, n, &pin)
    }
    /// Eingaben und Nachrichten verschicken
    pub(super) fn send(&mut self, w: &World) {
        let now = self.now;
        let Some(f) = self.role.follow() else { return };
        // Auch bei 240 Bildern genügen 60 Pakete
        if let (Some((_, epoch)), true) = (f.here, now.saturating_sub(f.sent) >= 15 * MS)
            && let Some(c) = f.door.conn()
        {
            f.sent = now;
            let mut b = Writer::new();
            w.cam.pos.to_array().iter().for_each(|v| b.signed(v.clamp(-1e6, 1e6).round() as i32));
            write_presses(&mut b, &f.own.open);
            let mut b = b.done();
            b.push(mark(STATE, epoch));
            c.card(None, b);
        }
        f.door.flush(&mut *f.line, now);
    }
    /// Nachricht an den Server
    pub fn ask(&mut self, message: usize, args: Vec<Value>) {
        let m = &self.rules.messages[message];
        if !m.watchers && self.me.is_some_and(|k| self.is_watcher(k)) {
            return;
        }
        let Some(f) = self.role.follow() else { return };
        let at = moment(f.shown);
        let mut b = Letter::Say { message, at, args }.write(&self.rules);
        let (Some((_, epoch)), Some(c)) = (f.here, f.door.conn()) else { return };
        if m.reliable {
            c.write(TALK, &b);
        } else {
            b.push(mark(SAY, epoch));
            c.card(None, b);
        }
    }
}
/// Ein Name, der aus dem Ordner des Spiels nicht hinausführt
pub fn plain(t: &str) -> bool {
    !t.contains("..") && !t.contains([':', '\\']) && !t.starts_with('/')
}

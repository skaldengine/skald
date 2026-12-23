//! Beim Mitspieler: Der Spiegel wird zur Welt. Andere stehen dort, wo sie vor einem Augenblick waren, dafür geht alles
//! gleichmäßig.
mod draw;
mod marks;
mod post;
mod show;
mod sim;
mod stand;

pub use post::plain;
pub use stand::weigh;

use super::{
    Deed, FINE, Net, Player, Role,
    letters::{Hurt, Letter, Peer, SAY, SORT, STATE, VOICE, mark},
    moment::moment,
    own::{Own, Pin},
    stage::Name,
    walk::Settled,
};
use crate::{scene::EntityDesc, world::World};
use skald_net::{
    bits::{Reader, Writer},
    conn::TALK,
    door::{Guest as Door, News, Phase},
    line::{Line, MS, SEC, Time},
    secret::Pair,
    share::{Birth, Clock, Mirror, Press, Value, write_presses},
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
    pub next: Option<(u64, u8, String)>,
    pub seat: usize,
    /// Noch nicht hingestellt: Die Beschreibung fehlt
    waiting: BTreeSet<u16>,
    /// Aus einer Zone, die hier gerade nicht da ist
    away: BTreeSet<u16>,
    /// Fehlt seit einer Unterbrechung und bleibt bis zu diesem Augenblick stehen
    absent: BTreeMap<u16, Birth>,
    patience: Time,
    /// Gemeldet und noch nicht in der Welt
    hurts: Vec<Hurt>,
    felled: Vec<u64>,
    /// Pakete über die Simulation der Szene, der Reihe nach
    sims: Vec<Vec<u8>>,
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
    /// Er will nicht weitermachen, wenn der Server geht
    pub declines: bool,
    /// Schlüssel, unter dem ihn die anderen dann finden, und wer sie sind
    pub pair: Option<Pair>,
    pub peers: Vec<Peer>,
    /// Er ist es, der weitermacht
    pub succeeds: bool,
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
            absent: BTreeMap::new(),
            patience: 0,
            hurts: vec![],
            felled: vec![],
            sims: vec![],
            scars: BTreeMap::new(),
            held: VecDeque::new(),
            own: Own::default(),
            pin: None,
            shown: 0.0,
            sent: 0,
            asked: 0,
            declines: false,
            pair: None,
            peers: vec![],
            succeeds: false,
        }
    }
    /// Alles, was an der Welt hing, gilt nicht mehr
    pub fn fresh(&mut self) {
        self.mirror.reset();
        self.mirror.came.clear();
        self.mirror.went.clear();
        self.waiting.clear();
        self.away.clear();
        self.absent.clear();
        self.patience = 0;
        self.hurts.clear();
        self.felled.clear();
        self.sims.clear();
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
        if f.is_called() {
            return self.succeed();
        }
        if let Phase::Over(why) = f.door.phase.clone() {
            self.memory.hold(None);
            self.deeds.push(Deed::Closed(why));
            self.alone();
        }
    }
    fn state_card(&mut self, data: &[u8]) -> Option<()> {
        let now = self.now;
        let (kind, data) = data.split_last()?;
        if kind & SORT == VOICE {
            return self.overheard(data);
        }
        let f = self.role.follow()?;
        if f.here.is_none_or(|h| h.1 & 63 != kind & 63) {
            return None;
        }
        if kind & SORT == SAY {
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
                    f.again(now);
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
        f.own.turn_to(w, figure);
        let mine = f.pin.as_mut()?.1.take()?;
        let mut r = Reader::new(&mine);
        let n = r.get(32).ok()?;
        f.own.last = n;
        if !r.bit().ok()? {
            while f.own.open.front().is_some_and(|o| o.n <= n) {
                f.own.open.pop_front();
            }
            // Beim Server fährt es gerade niemand nach Eingaben
            f.own.turn_to(w, None);
            return None;
        }
        let ent = figure?;
        let pin = Pin::read(&mut r, &self.stage, ent).ok()?;
        // Ohne `net.move` weiß hier niemand, wohin es lenkt: Dann zeigt es, was der Server sagt
        if pin.is_car() && !self.moves {
            return None;
        }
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

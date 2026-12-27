mod draw;
mod hang;
mod marks;
mod post;
mod show;
mod sim;
mod stand;

pub use post::plain;
pub use stand::weigh;

use super::{
    Deed, FINE, Net, Player, Role,
    letters::{Hurt, Letter, Peer, SAY, SORT, Soil, VOICE, mark},
    mates::inputs,
    moment::moment,
    own::Own,
    stage::Name,
};
use crate::{scene::EntityDesc, world::World};
use skald_net::{
    conn::TALK,
    door::{Guest as Door, News, Phase},
    line::{Line, MS, SEC, Time},
    secret::Pair,
    share::{Birth, Clock, Mirror, Value},
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

struct Held {
    at: u32,
    since: Time,
    to: Option<usize>,
    message: usize,
    args: Vec<Value>,
}
pub struct Call {
    pub session: u64,
    pub epoch: u8,
    pub scene: String,
    pub preload: Vec<String>,
}
pub struct Follow {
    pub door: Door,
    pub line: Box<dyn Line>,
    pub mirror: Mirror,
    pub clock: Clock,
    pub kinds: Vec<Option<EntityDesc>>,
    pub here: Option<(u64, u8)>,
    pub next: Option<Call>,
    pub seat: usize,
    waiting: BTreeSet<u16>,
    away: BTreeSet<u16>,
    absent: BTreeMap<u16, Birth>,
    patience: Time,
    hurts: Vec<Hurt>,
    felled: Vec<u64>,
    soil: Vec<Soil>,
    sims: Vec<Vec<u8>>,
    wished: Time,
    scars: BTreeMap<Name, Hurt>,
    held: VecDeque<Held>,
    pub own: Own,
    pub shown: f64,
    sent: Time,
    asked: Time,
    pub declines: bool,
    pub pair: Option<Pair>,
    pub peers: Vec<Peer>,
    pub succeeds: bool,
    pub missed: bool,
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
            soil: vec![],
            sims: vec![],
            wished: 0,
            scars: BTreeMap::new(),
            held: VecDeque::new(),
            own: Own::default(),
            shown: 0.0,
            sent: 0,
            asked: 0,
            declines: false,
            pair: None,
            peers: vec![],
            succeeds: false,
            missed: false,
        }
    }
    fn seated(&mut self, seat: usize, again: bool) {
        if let Some(h) = self.here.as_mut().filter(|_| !again || seat != self.seat) {
            h.0 = !h.0;
        }
        self.seat = seat;
    }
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
        self.soil.clear();
        self.sims.clear();
        self.scars.clear();
        self.held.clear();
        self.kinds.clear();
        self.own.reset();
        self.clock.reset();
    }
    pub fn hold(&mut self, at: u32, since: Time, to: Option<usize>, message: usize, args: Vec<Value>) {
        if self.held.len() < post::MOST {
            self.held.push_back(Held { at, since, to, message, args });
        }
    }
}
impl Net {
    pub fn wanted(&self) -> Option<(&str, &[String])> {
        match &self.role {
            Role::Follow(f) => f.next.as_ref().map(|n| (&n.scene[..], &n.preload[..])),
            _ => None,
        }
    }
    pub(super) fn arrive(&mut self) {
        let Some(f) = self.role.follow() else { return };
        let Some(Call { session, epoch, .. }) = f.next.take_if(|n| n.scene == self.scene) else { return };
        let old = f.here.replace((session, epoch));
        if old.is_none_or(|o| o.0 != session) {
            let (k, name) = (f.seat, f.door.wish.name.clone());
            self.players.iter_mut().for_each(|p| *p = None);
            self.players[k] = Some(Player::new(&name));
            self.me = Some(k);
            self.seat_mates();
        }
    }
    pub(super) fn hear_host(&mut self) {
        let now = self.now;
        let Some(f) = self.role.follow() else { return };
        if std::mem::take(&mut f.missed) {
            f.again(now);
            self.tell_ready();
        }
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
                News::Joined { seat, again } => {
                    if let Some(f) = self.role.follow() {
                        f.seated(seat.min(self.rules.seats() - 1), again);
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
            self.ended = Some(why.clone());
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
                f.hold(at, now, Some(f.seat), message, args);
            }
            return Some(());
        }
        let (tick, mine) = match f.mirror.read(data) {
            Ok(all) => all,
            Err(e) => {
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
            && f.own.pin.as_ref().is_none_or(|p| p.0 < tick)
        {
            f.own.pin = Some((tick, Some(m)));
        }
        Some(())
    }
    pub(super) fn send(&mut self, w: &World) {
        let (now, view) = (self.now, self.mates.first.view);
        let Some(f) = self.role.follow() else { return };
        if let (Some((_, epoch)), true) = (f.here, now.saturating_sub(f.sent) >= 15 * MS)
            && let Some(c) = f.door.conn()
        {
            f.sent = now;
            c.card(None, inputs(w, view, &f.own, epoch));
        }
        f.door.flush(&mut *f.line, now);
        self.send_mates(w);
    }
    pub fn ask(&mut self, by: usize, message: usize, args: Vec<Value>) {
        let m = &self.rules.messages[message];
        if !m.watchers && self.is_watcher(by) {
            return;
        }
        let (reliable, other) = (m.reliable, self.me != Some(by));
        let Some(f) = self.role.follow() else { return };
        let at = moment(f.shown);
        let mut b = Letter::Say { message, at, args }.write(&self.rules);
        if other {
            return self.write_for(by, reliable, b);
        }
        let (Some((_, epoch)), Some(c)) = (f.here, f.door.conn()) else { return };
        if reliable {
            c.write(TALK, &b);
        } else {
            b.push(mark(SAY, epoch));
            c.card(None, b);
        }
    }
}

//! Das zweite Modell: Alle rechnen dasselbe Spiel in festen Schritten und schicken einander nur Eingaben. Was noch nicht
//! da ist, wird angenommen. War es falsch, spult das Spiel zurück und rechnet neu (`script/roll.rs`). Auch wer allein
//! spielt, rechnet so, dann ist nur immer alles schon da.
mod facts;
mod mail;

pub use facts::{Fact, facts, read as read_facts, write as write_facts};

use super::{Deed, Net, Player, letters::Letter, players::press, rules::From, stage::Stage};
use crate::{input::Input, world::World};
use glam::Vec3;
use serde_json::{Map, Value};
use skald_net::{
    door::{Guest, Host, clean},
    line::{Line, Time},
    roll::{Beat, Roll},
    share::Value as Shared,
};
use std::collections::BTreeMap;

pub enum Way {
    Alone,
    Host(Box<Host>),
    Guest(Box<Guest>),
}
/// Runde, in die ein Gast gleich einsteigt
pub struct Coming {
    session: u64,
    epoch: u8,
    pub scene: String,
    pub seed: u64,
    pub store: Map<String, Value>,
    to: u32,
    data: Vec<u8>,
}
pub struct Round {
    pub way: Way,
    line: Option<Box<dyn Line>>,
    pub roll: Roll,
    session: u64,
    epoch: u8,
    /// Womit die Runde begann
    seed: u64,
    store: String,
    coming: Option<Coming>,
    /// Gast: Er rechnet die Runde des Gastgebers
    here: bool,
    seat: usize,
    /// Wem schon gesagt wurde, dass er anders rechnet
    told: Vec<bool>,
    /// Stände an jedem [`CHECK`]. Schritt
    sums: BTreeMap<u32, Vec<Fact>>,
    pub desyncs: u32,
    /// So oft in dieser Runde. Eine neue fängt neu an
    tries: u32,
    /// Der letzte Unterschied in Worten
    pub fault: Option<String>,
    /// Name dieses Spielers
    pub name: String,
    /// Schritte, die noch einmal gerechnet wurden
    pub again: u32,
    /// Angefangene Schritte
    part: f64,
    sent: Time,
}
/// Sinus und Verwandte rechnet Windows auf neueren Prozessoren anders als auf alten. Ab jetzt überall gleich.
fn same_rounding() {
    #[cfg(all(windows, target_env = "msvc", target_arch = "x86_64"))]
    {
        unsafe extern "C" {
            fn _set_FMA3_enable(on: i32) -> i32;
        }
        // Nur ein Schalter der C-Bibliothek, er berührt keinen Speicher
        unsafe { _set_FMA3_enable(0) };
    }
}
/// Alle so viele Schritte wird verglichen
pub const CHECK: u32 = 60;

/// Was vom Netz zu einem Stand des Spiels gehört
pub struct Kept {
    players: Vec<Option<Player>>,
    parted: Vec<(usize, Player)>,
    stage: Stage,
}
impl Round {
    pub(super) fn new(seats: usize, window: u32) -> Self {
        same_rounding();
        Self {
            way: Way::Alone,
            line: None,
            roll: Roll::new(seats, Some(0), true, window),
            session: u64::from_le_bytes(skald_net::secret::random()),
            epoch: 0,
            seed: 0,
            store: "{}".into(),
            coming: None,
            here: false,
            seat: 0,
            told: vec![false; seats],
            sums: BTreeMap::new(),
            desyncs: 0,
            tries: 0,
            fault: None,
            name: "Player 1".into(),
            again: 0,
            part: 0.0,
            sent: 0,
        }
    }
    pub fn online(&self) -> bool {
        match &self.way {
            Way::Alone => false,
            Way::Host(_) => true,
            Way::Guest(_) => self.here,
        }
    }
    pub fn is_guest(&self) -> bool {
        matches!(self.way, Way::Guest(_)) && self.here
    }
    /// Sitzt dort nach allem, was feststeht, jemand?
    fn sits(&self, k: usize) -> bool {
        let t = &self.roll.tracks[k];
        t.have.checked_sub(1).is_some_and(|s| t.at(s).here)
    }
    /// Wie viele Schritte in diesem Bild zu rechnen sind. `true`: Er holt auf und rechnet, so schnell es geht
    pub fn due(&mut self, dt: f32, now: Time, rate: f64) -> (u32, bool) {
        if self.is_guest() {
            let b = self.roll.behind(now, rate).unwrap_or(0.0);
            let n = b.max(0.0) as u32;
            self.part = (b - n.min(4) as f64).clamp(0.0, 1.0);
            return if n > 30 { (n, true) } else { (n.min(4), false) };
        }
        self.part += dt as f64 * rate;
        let n = self.part as u32;
        self.part -= n as f64;
        (n.min(4), false)
    }
    /// Wie weit das Bild zwischen den letzten beiden Schritten steht
    pub fn part(&self) -> f32 {
        self.part as f32
    }
}
impl Net {
    pub fn round(&mut self) -> Option<&mut Round> {
        self.role.roll()
    }
    /// Die Szene steht, ihr Skript läuft noch nicht: Eine neue Runde beginnt
    pub(super) fn enter_round(&mut self, w: &mut World) {
        self.scene = w.scene_name.clone();
        self.stage = Stage::new(&self.rules, w, true);
        self.deeds.clear();
        self.parted.clear();
        self.players.iter_mut().for_each(|p| *p = None);
        w.base = None;
        let (seats, window) = (self.players.len(), self.rules.desc.window);
        let Some(r) = self.role.roll() else { return };
        r.sums.clear();
        r.told.fill(false);
        (r.again, r.part) = (0, 0.0);
        let guest = r.coming.take_if(|c| c.scene == self.scene);
        r.here = guest.is_some();
        if let Some(c) = guest {
            r.roll = Roll::new(seats, Some(r.seat), false, window);
            if (r.session, r.epoch) != (c.session, c.epoch) {
                r.tries = 0;
            }
            (r.session, r.epoch, r.seed) = (c.session, c.epoch, c.seed);
            r.store = serde_json::to_string(&c.store).unwrap_or_default();
            if r.roll.read_round(c.to, &c.data).is_err() {
                log::warn!("net: the host sent a round that makes no sense");
            }
            self.me = Some(r.seat);
            return self.round_ready();
        }
        r.store = serde_json::to_string(&w.store).unwrap_or_else(|_| "{}".into());
        r.epoch = r.epoch.wrapping_add(1);
        r.roll = Roll::new(seats, self.me, true, window);
        r.roll.say(r.name.clone().into_bytes());
        self.begin_round_all();
    }
    /// Die Runde, die hier läuft, für andere öffnen. `player`: So heißt der Spieler hier, `None`: Hier spielt niemand
    pub(super) fn host_round(&mut self, mut door: Host, line: Box<dyn Line>, player: Option<String>) {
        let me = self.me.take().unwrap_or(0);
        let Some(r) = self.role.roll() else { return };
        match player {
            Some(n) => {
                r.name = if n.is_empty() { r.name.clone() } else { n };
                door.sit_at(me, &r.name, false);
                self.me = Some(me);
            }
            None => {
                r.roll.me = None;
                r.roll.seat(me, false, b"");
            }
        }
        r.open(Way::Host(Box::new(door)), line);
        self.awake = true;
    }
    /// Szene und Anfang der Runde, in die dieser Gast einsteigen soll
    pub fn coming(&self) -> Option<&Coming> {
        if let super::Role::Roll(r) = &self.role { r.coming.as_ref() } else { None }
    }
    /// Zufall, mit dem die nächste Szene entsteht
    pub fn set_seed(&mut self, seed: u64) {
        if let Some(r) = self.role.roll() {
            r.seed = seed;
        }
    }
    /// Eigene Eingabe für den nächsten Schritt
    pub fn press_step(&mut self, input: &Input, w: &World) {
        let (rate, delay) = (self.rules.desc.tick as f32, self.rules.desc.delay);
        let mut i = input.clone();
        if w.desk.seized {
            (i.mv, i.look, i.down) = Default::default();
        }
        let press = press(&i, 1.0 / rate, &w.cam);
        let Some(r) = self.role.roll() else { return };
        if !matches!(r.way, Way::Guest(_)) || r.sits(r.seat) || !r.here {
            r.roll.press(Beat { here: true, press, talk: vec![] }, delay);
        }
    }
    /// Beginn eines Schritts: wer kommt und geht, wer was drückt, wer was sagt
    pub fn turn(&mut self, w: &mut World, t: u32) {
        let Some(r) = self.role.roll() else { return };
        let beats = r.roll.step(t);
        self.bury(w);
        self.parted.clear();
        self.stage.secs += 1.0 / self.rules.desc.tick as f64;
        for (k, b) in beats.into_iter().enumerate() {
            let sat = self.players[k].as_ref().is_some_and(|p| !p.bot);
            if b.here != sat
                && let Some(p) = self.players[k].take()
            {
                self.deeds.push(Deed::Leave(k, if p.bot { "made room" } else { "left" }.into(), p.serial));
                self.parted.push((k, p));
            }
            if b.here && !sat {
                let name = String::from_utf8_lossy(&b.talk).into_owned();
                let name = if name.is_empty() { format!("Player {}", k + 1) } else { name };
                self.players[k] = Some(Player { serial: t * 64 + k as u32 + 1, ..Player::new(&name) });
                self.deeds.push(Deed::Join(k));
            } else if !b.talk.is_empty()
                && let Ok(Letter::Say { message, args, .. }) = Letter::read(&b.talk, &self.rules)
                && self.rules.messages[message].from == From::Client
            {
                let fit = |v| if let Shared::Text(t) = v { Shared::Text(clean(t)) } else { v };
                let args = args.into_iter().map(fit).collect();
                self.deeds.push(Deed::Say { message, from: Some(k), to: None, args });
            }
            if let Some(p) = self.players[k].as_mut() {
                (p.fresh, p.spent) = (0, 0);
                if b.here {
                    p.turn(b.press);
                }
            }
        }
    }
    /// Figuren, für die jetzt `net.move` an der Reihe ist
    pub fn walkers(&self, w: &World) -> Vec<(usize, u32)> {
        let one = |(k, p): (usize, &Player)| Some((k, p.figure?));
        self.seats().filter(|p| !p.1.bot).filter_map(one).filter(|p| w.get(p.1).is_some()).collect()
    }
    pub fn keep(&self) -> Kept {
        Kept { players: self.players.clone(), parted: self.parted.clone(), stage: self.stage.clone() }
    }
    pub fn go_back(&mut self, k: &Kept) {
        (self.players, self.parted, self.stage) = (k.players.clone(), k.parted.clone(), k.stage.clone());
        self.deeds.clear();
    }
    /// Stand vor dem Schritt `t` merken, um ihn zu vergleichen
    pub fn check(&mut self, w: &World, t: u32) {
        if !t.is_multiple_of(CHECK) {
            return;
        }
        let all = facts(&self.stage, w);
        let Some(r) = self.role.roll().filter(|r| r.online()) else { return };
        r.sums.insert(t, all);
        while r.sums.len() > 8 {
            r.sums.pop_first();
        }
    }
    /// Nachricht dieses Spielers. Sie gilt bei allen im selben Schritt
    pub fn say_all(&mut self, message: usize, args: Vec<Shared>) -> bool {
        let b = Letter::Say { message, at: 0, args }.write(&self.rules);
        self.replaying || self.role.roll().is_none_or(|r| r.roll.say(b))
    }
}
/// Zwischen zwei Lagen
pub fn between(a: (glam::Quat, Vec3), b: (glam::Quat, Vec3), k: f32) -> (glam::Quat, Vec3) {
    (a.0.slerp(b.0, k), a.1.lerp(b.1, k))
}

//! Mehrere Leute vor einem Bildschirm, jeder mit eigenem Gerät und eigenem Bild. Auf dem eigenen Server bekommt jeder
//! einen Platz wie alle anderen. Auf einem fremden hat jeder nach dem ersten eine kleine Leitung für sich: seine
//! Eingaben, seine Figur, Nachrichten an ihn. Die Welt kommt nur einmal, über die Leitung des ersten.
mod wire;

use super::{Deed, Net, Player, Role, own::Own, players::press};
use crate::{input::Seat, world::World};
use anyhow::{Context, Result, bail};
use skald_net::{door::News, line::Line, share::Press};
use std::collections::BTreeMap;

use wire::Wire;
pub(super) use wire::inputs;

/// So viele kommen zum ersten dazu
pub const MATES: usize = 3;

/// Womit jemand spielt und wohin er dabei sieht
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hands {
    /// Nur dieses Gerät, ein Platz in `input::SEATS`. `None`: alle zusammen
    pub device: Option<usize>,
    /// Sein Bild auf dem geteilten Schirm, ab 0
    pub view: usize,
}
#[derive(Default)]
pub struct PersonOpts {
    pub hands: Hands,
    pub name: String,
    /// Eintrittskarte, wenn der Server welche verlangt. Jede gilt nur einmal
    pub token: String,
}
/// Einer nach dem ersten
pub struct Mate {
    /// Sein Platz im Spiel, sobald er einen hat
    pub seat: Option<usize>,
    pub hands: Hands,
    name: String,
    token: String,
    wire: Option<Box<Wire>>,
}
/// Statt echter Anschlüsse: die Leitung für den Nächsten mit dieser Nummer
pub type Lines = Box<dyn Fn(usize) -> Box<dyn Line>>;
#[derive(Default)]
pub struct Mates {
    /// Gerät und Bild des ersten
    pub first: Hands,
    /// Ab 1, der wievielte er vor diesem Schirm ist
    pub list: BTreeMap<usize, Mate>,
    pub lines: Option<Lines>,
    /// Für wen die Nachricht war, die das Skript gerade liest
    pub hearer: Option<usize>,
    /// Figuren von Leuten, die aufgestanden sind. Sie gehören wieder ganz dem Server
    left: Vec<u32>,
}
impl Mates {
    /// Der wievielte womit spielt und wohin er sieht
    pub fn hands(&self) -> Vec<(usize, Hands)> {
        [(0, self.first)].into_iter().chain(self.list.iter().map(|(n, m)| (*n, m.hands))).collect()
    }
}
impl Hands {
    pub fn press(&self, w: &World) -> Press {
        let mut i = w.input.clone();
        let own = match (self.device, &w.input.seats) {
            (Some(k), Some(all)) => all.get(k).copied(),
            (Some(k), None) if k > 0 => Some(Seat::default()),
            // Ohne Fenster kennt niemand einzelne Geräte
            _ => None,
        };
        if let (Some(s), Some(k)) = (own, self.device) {
            (i.mv, i.look, i.down, i.pull, i.pad) = (s.mv, s.look, s.down, s.pull, k > 1);
            if k > 0 {
                i.wheel = 0.0;
            }
        }
        if w.desk.seized {
            (i.mv, i.look, i.down) = Default::default();
        }
        press(&i, w.dt, w.eye_of(self.view))
    }
}
/// Beim Mitspieler: was von der Figur auf dem Platz `k` vorausgerechnet ist, wenn er hier sitzt
pub(super) fn own_of<'a>(role: &'a mut Role, mates: &'a mut Mates, me: Option<usize>, k: usize) -> Option<&'a mut Own> {
    let Role::Follow(f) = role else { return None };
    f.here?;
    if me == Some(k) {
        return Some(&mut f.own);
    }
    let m = mates.list.values_mut().find(|m| m.seat == Some(k))?;
    m.wire.as_mut().map(|w| &mut w.own)
}
impl Net {
    /// Alle vor diesem Bildschirm, die einen Platz haben, der erste zuerst
    pub fn locals(&self) -> Vec<(usize, Hands)> {
        let first = self.me.map(|k| (k, self.mates.first));
        first.into_iter().chain(self.mates.list.values().filter_map(|m| Some((m.seat?, m.hands)))).collect()
    }
    pub fn is_local(&self, k: usize) -> bool {
        self.me == Some(k) || self.mates.list.values().any(|m| m.seat == Some(k))
    }
    /// Platz des Soundsovielten vor diesem Bildschirm, ab 0
    pub fn seat_of(&self, n: usize) -> Option<usize> {
        if n == 0 { self.me } else { self.mates.list.get(&n)?.seat }
    }
    /// Dinge, die dieses Programm selbst vorausrechnet
    pub(super) fn own_things(&self) -> Vec<u32> {
        let Role::Follow(f) = &self.role else { return vec![] };
        let more = self.mates.list.values().filter_map(|m| m.wire.as_ref()?.own.ent);
        f.own.ent.into_iter().chain(more).collect()
    }
    /// Der Soundsovielte vor diesem Bildschirm, ab 0: mit diesem Gerät und durch dieses Bild. Wer neu ist, bekommt einen
    /// Platz im Spiel
    pub fn person(&mut self, n: usize, o: PersonOpts) -> Result<()> {
        if n > MATES {
            bail!("net.person({}): up to {} people play at one computer", n + 1, MATES + 1);
        }
        if self.rules.roll() {
            bail!("net.person: with model = \"rollback\" there is one player per computer");
        }
        if n == 0 {
            self.mates.first = o.hands;
            if let Some(p) = self.me.and_then(|k| self.players[k].as_mut()).filter(|_| !o.name.is_empty())
                && matches!(self.role, Role::Alone)
            {
                p.name = o.name;
            }
            return Ok(());
        }
        if let Some(m) = self.mates.list.get_mut(&n) {
            m.hands = o.hands;
            return Ok(());
        }
        let name = if o.name.is_empty() { format!("Player {}", n + 1) } else { o.name };
        let seat = if self.leads() { Some(self.seat_here(&name)?) } else { None };
        self.mates.list.insert(n, Mate { seat, hands: o.hands, name, token: o.token, wire: None });
        seat.into_iter().for_each(|k| self.greet(k));
        self.awake = true;
        Ok(())
    }
    /// Platz im eigenen Spiel
    fn seat_here(&mut self, name: &str) -> Result<usize> {
        let mut free = (0..self.rules.desc.players).filter(|k| self.players[*k].is_none());
        let k = match &mut self.role {
            Role::Serve(s) => free.find(|k| s.door.sit_at(*k, name, false)),
            _ => free.next(),
        };
        let k = k.context("net.person: the game is full, see players in net.toml")?;
        self.players[k] = Some(Player::new(name));
        self.deeds.push(Deed::Join(k));
        self.tell_roster();
        Ok(k)
    }
    /// Er steht auf
    pub fn person_leaves(&mut self, n: usize) {
        let Some(m) = self.mates.list.remove(&n) else { return };
        let now = self.now;
        if let Some(mut w) = m.wire {
            self.mates.left.extend(w.own.ent);
            return w.hang_up(now);
        }
        let Some(k) = m.seat.filter(|_| self.leads()) else { return };
        if let Some(s) = self.role.serve() {
            s.door.kick(k, "left", &mut *s.line, now);
            // Auf dem Platz kann schon der Nächste sitzen, wenn das Bild zu Ende ist
            s.door.news.retain(|n| !matches!(n, News::Left { seat, .. } if *seat == k));
        }
        if let Some(p) = self.players[k].take() {
            self.deeds.push(Deed::Leave(k, "left".into(), p.serial));
            self.parted.push((k, p));
        }
        self.tell_roster();
    }
    /// Einer nach dem ersten hat seinen Platz verloren oder keinen bekommen
    fn deny(&mut self, n: usize, why: String) {
        log::warn!("net: person {} at this computer has no place in the game: {why}", n + 1);
        if let Some(m) = self.mates.list.remove(&n) {
            self.mates.left.extend(m.wire.and_then(|w| w.own.ent));
        }
        self.deeds.push(Deed::Denied(n, why));
    }
    /// Das Spiel geht hier allein weiter: Wer noch keinen Platz hat, bekommt jetzt einen
    pub(super) fn settle_mates(&mut self) {
        for n in 1..=MATES {
            let Some(m) = self.mates.list.get_mut(&n) else { continue };
            m.wire = None;
            let sits = |k: &usize| *k < self.rules.desc.players && self.players[*k].is_some() && self.me != Some(*k);
            m.seat = m.seat.filter(sits);
            if m.seat.is_some() {
                continue;
            }
            let name = m.name.clone();
            match self.seat_here(&name) {
                Ok(k) => self.mates.list.get_mut(&n).into_iter().for_each(|m| m.seat = Some(k)),
                Err(e) => self.deny(n, e.to_string()),
            }
        }
    }
    /// Wer aufstand, lenkt nichts mehr voraus
    pub(super) fn let_go(&mut self, w: &mut World) {
        for e in std::mem::take(&mut self.mates.left) {
            w.car_back(e, true);
            w.lead2(e, true);
        }
    }
}

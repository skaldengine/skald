//! Miteinander reden: Der Server reicht gepackte Stücke weiter, ohne hineinzuhören, und entscheidet, wer wen hört.
use super::{
    Net, Role,
    letters::{VOICE, mark},
};
use crate::world::{Call, World};
use serde::Deserialize;
use skald_net::{
    line::{SEC, Time},
    share::Value,
};
use skald_sound::talk::LARGEST;
use std::collections::BTreeSet;

/// Wer jemanden hört, der redet
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum To {
    Nobody,
    #[default]
    All,
    Team,
    /// Wer nahe genug steht, und zwar von dort
    Near,
}
impl To {
    pub fn parse(t: &str) -> Option<Self> {
        Some(match t {
            "nobody" => Self::Nobody,
            "all" => Self::All,
            "team" => Self::Team,
            "near" => Self::Near,
            _ => return None,
        })
    }
}
/// `[voice]` in `net.toml`
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct VoiceDesc {
    pub to: To,
    /// Meter
    pub range: f32,
    /// kbit/s
    pub rate: f32,
    /// Auch wer nur zusieht, darf reden
    pub watchers: bool,
}
impl Default for VoiceDesc {
    fn default() -> Self {
        Self { to: To::All, range: 25.0, rate: 24.0, watchers: false }
    }
}
/// So viele hört einer zugleich, mehr versteht niemand
const MOST: usize = 8;
/// Stücke je Sekunde, etwas mehr als die 50 eines Redners, und so viele auf einmal, wenn seine Leitung stockte
const RATE: f32 = 60.0;
const BURST: f32 = 25.0;
/// Mehr als so viele warten nie, auch wenn der Server sie schickt
const WAITING: usize = 512;
/// So viele bleiben liegen, wo niemand sie abholt, weil es keinen Ton gibt
const UNHEARD: usize = 100;
/// Im Byte mit dem Platz: Die Stimme kommt von seiner Figur
const PLACED: u8 = 1 << 6;

/// Was der Server über das Reden und Hören eines Platzes weiß
#[derive(Default)]
pub struct Phone {
    /// Noch erlaubte Stücke, und wann das zuletzt gezählt wurde
    left: f32,
    at: Time,
    /// Wen er gerade hört und seit wann nicht mehr
    ears: Vec<(usize, Time)>,
    /// Seit dem letzten Stand an ihn verschickt
    pub bytes: usize,
}
impl Phone {
    fn may(&mut self, now: Time) -> bool {
        let secs = now.saturating_sub(self.at) as f32 / SEC as f32;
        (self.left, self.at) = ((self.left + secs * RATE).min(BURST), now);
        let ok = self.left >= 1.0;
        self.left -= ok as u8 as f32;
        ok
    }
    /// Hört er den noch, neben allen anderen?
    fn takes(&mut self, from: usize, now: Time) -> bool {
        self.ears.retain(|e| now.saturating_sub(e.1) < SEC / 2);
        if let Some(e) = self.ears.iter_mut().find(|e| e.0 == from) {
            e.1 = now;
            return true;
        }
        let room = self.ears.len() < MOST;
        self.ears.extend(room.then_some((from, now)));
        room
    }
}
/// Ein Stück auf seinem Weg
pub struct Piece {
    seat: usize,
    placed: bool,
    n: u16,
    data: Vec<u8>,
}
fn piece(data: &[u8]) -> Option<(u16, &[u8])> {
    let (n, b) = data.split_first_chunk::<2>()?;
    (1..=LARGEST).contains(&b.len()).then_some((u16::from_le_bytes(*n), b))
}
impl Net {
    /// Stück von einem Gast. `None`: Unsinn
    pub(super) fn spoken(&mut self, k: usize, data: &[u8]) -> Option<()> {
        let v = self.rules.desc.voice?;
        let (n, b) = piece(data)?;
        let now = self.now;
        let allowed = v.watchers || !self.is_watcher(k);
        let s = self.role.serve()?;
        let seat = &mut s.seats[k];
        if !allowed || !seat.ready {
            return Some(());
        }
        if seat.phone.may(now) {
            self.pieces.push(Piece { seat: k, placed: false, n, data: b.to_vec() });
        } else {
            s.refused += 1;
        }
        Some(())
    }
    /// Stück, das der Server weiterreicht
    pub(super) fn overheard(&mut self, data: &[u8]) -> Option<()> {
        self.rules.desc.voice?;
        let (seat, data) = data.split_first()?;
        let (n, b) = piece(data)?;
        if self.pieces.len() < WAITING {
            let (seat, placed) = ((seat & 63) as usize, seat & PLACED != 0);
            self.pieces.push(Piece { seat, placed, n, data: b.to_vec() });
        }
        Some(())
    }
    /// Einmal je Bild, nach der Post: verteilen, was gesagt wurde
    pub(super) fn voices(&mut self, w: &mut World) {
        let Some(v) = self.rules.desc.voice else { return };
        let may = self.online() && self.me.is_some_and(|k| v.watchers || !self.is_watcher(k));
        if w.others.calls.heard.len() > UNHEARD {
            w.others.calls.heard.clear();
        }
        w.others.calls.talk = (self.talks && may).then_some((v.rate * 1000.0) as i32);
        w.others.calls.since = 0.0;
        let said = std::mem::take(&mut w.others.calls.said);
        let mut all = std::mem::take(&mut self.pieces);
        if let Role::Follow(f) = &mut self.role {
            if let (true, Some((_, epoch)), Some(c)) = (may, f.here, f.door.conn()) {
                for (n, b) in said {
                    let mut d = n.to_le_bytes().to_vec();
                    d.extend(b);
                    d.push(mark(VOICE, epoch));
                    c.card(None, d);
                }
            }
            let calls: Vec<Call> = all.into_iter().filter_map(|p| self.call(p, v.range, w)).collect();
            w.others.calls.heard.extend(calls);
            return;
        }
        if let (Some(seat), true) = (self.me, may) {
            all.extend(said.into_iter().map(|(n, data)| Piece { seat, placed: false, n, data }));
        }
        for p in all {
            self.relay(p, v.range, w);
        }
    }
    /// Für die Ohren hier
    fn call(&self, p: Piece, range: f32, w: &World) -> Option<Call> {
        let who = self.players.get(p.seat)?.as_ref().filter(|q| !q.muted)?;
        let from = who.figure.or(who.watching).filter(|e| p.placed && w.get(*e).is_some());
        // Steht er in einem Teil der Welt, den es hier nicht gibt, ist er auch nicht zu hören
        (from.is_some() || !p.placed).then_some(Call { seat: p.seat, n: p.n, data: p.data, from, range })
    }
    /// An alle, die ihn hören sollen
    fn relay(&mut self, mut p: Piece, range: f32, w: &mut World) {
        let k = p.seat;
        // Hat der Server eben aufgelegt, kann noch ein Stück von ihm daliegen, mit einem Platz, den es hier nicht gibt
        if self.players.get(k).and_then(|q| q.as_ref()).is_none_or(|q| q.muted) {
            return;
        }
        let body = |k: usize| self.players[k].as_ref().and_then(|q| q.figure.or(q.watching));
        let at = |k: usize| w.get(body(k)?).map(|e| e.pos);
        let team = |k: usize| self.stage.team(body(k)?).filter(|t| **t != Value::None);
        let (here, side) = (at(k), team(k));
        let hears = |j: usize| match self.speak_to {
            To::Nobody => false,
            To::All => true,
            To::Team => side.is_some() && team(j) == side,
            To::Near => here.zip(at(j)).is_some_and(|(a, b)| a.distance(b) <= range),
        };
        // Vor einem Bildschirm hört man alles einmal, und sich gegenseitig ohnehin
        let mut ears = BTreeSet::new();
        for j in (0..self.players.len()).filter(|j| *j != k && self.players[*j].is_some() && hears(*j)) {
            ears.insert(self.first_of(j));
        }
        ears.remove(&self.first_of(k));
        p.placed = self.speak_to == To::Near;
        let (me, now) = (self.me, self.now);
        if let Some(s) = self.role.serve() {
            let mut d = vec![k as u8 | if p.placed { PLACED } else { 0 }];
            d.extend(p.n.to_le_bytes());
            d.extend(&p.data);
            d.push(mark(VOICE, s.epoch));
            for j in ears.iter().copied().filter(|j| Some(*j) != me) {
                let seat = &mut s.seats[j];
                if seat.ready
                    && let Some(c) = s.door.conn(j)
                    && seat.phone.takes(k, now)
                {
                    seat.phone.bytes += d.len();
                    c.card(None, d.clone());
                }
            }
        }
        if me.is_some_and(|m| ears.contains(&m)) {
            let c = self.call(p, range, w);
            w.others.calls.heard.extend(c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nobody_drowns_the_others_out() {
        let mut p = Phone::default();
        let t = 100 * SEC;
        assert_eq!((0..200).filter(|_| p.may(t)).count(), 25);
        // Eine Sekunde lang doppelt so viel, wie einer reden kann
        assert!((55..=65).contains(&(1..=100).filter(|i| p.may(t + i * SEC / 100)).count()));
        assert_eq!((0..20).filter(|k| p.takes(*k, t)).count(), MOST);
        assert!(p.takes(0, t + SEC / 4) && !p.takes(9, t + SEC / 4));
        assert!(p.takes(9, t + SEC * 3 / 5) && p.takes(0, t + SEC * 3 / 5));
    }
}

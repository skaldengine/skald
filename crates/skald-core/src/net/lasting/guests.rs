//! Leute einer Welt, die bleibt: wiedererkennen, was sie hatten zurückgeben, merken, aussperren.
use super::{super::Net, Rank, Spot, people::Ban};
use serde_json::Value;
use skald_net::{
    door::{Who, own_of, person, today},
    secret::spell,
};

impl Net {
    /// Beim Öffnen: Wer hier schon sitzt, ist auch jemand
    pub(in crate::net) fn greet_all(&mut self) {
        if let Some(l) = &self.lasting {
            let mut folk = l.people.folk();
            folk.shut = l.shut;
            self.role.serve().into_iter().for_each(|s| s.door.folk = Some(std::mem::take(&mut folk)));
        }
        (0..self.players.len()).for_each(|k| self.greet(k));
    }
    /// Der wievielte vor diesem Bildschirm sitzt auf diesem Platz?
    fn place_here(&self, k: usize) -> Option<usize> {
        if self.me == Some(k) {
            return Some(0);
        }
        self.mates.list.iter().find(|m| m.1.seat == Some(k)).map(|m| *m.0)
    }
    fn who_sits(&mut self, k: usize) -> Option<Who> {
        let public = self.lasting.as_ref()?.pair.public;
        match self.place_here(k) {
            Some(n) => Some(person(&own_of(&self.memory.own(), n), &public)),
            None => self.role.serve()?.door.who(k),
        }
    }
    /// Jemand nahm Platz: Er bekommt zurück, was von ihm bekannt ist
    pub(in crate::net) fn greet(&mut self, k: usize) {
        let (who, now) = (self.who_sits(k), self.now);
        let here = self.me == Some(k);
        let Some(p) = self.players[k].as_mut().filter(|p| !p.bot) else { return };
        p.rank = if here { Rank::Host } else { Rank::Player };
        let (Some(l), Some(who)) = (&mut self.lasting, who) else { return };
        let q = l.people.meet(who, &p.name);
        (p.who, p.since) = (Some(who), now);
        (p.kept, p.last, p.rank) = (q.kept.clone(), q.place.clone(), p.rank.max(q.rank));
        if let Some(f) = self.role.serve().and_then(|s| s.door.folk.as_mut()) {
            f.know(who);
        }
    }
    /// Was das Skript über einen Mitspieler behalten will und wo er steht. Auch wenn er in diesem Bild ging
    pub fn remember_player(&mut self, serial: u32, kept: Option<Value>, spot: Option<Spot>) {
        let now = self.now;
        let here = self.players.iter_mut().flatten().find(|p| p.serial == serial);
        let gone = self.parted.iter_mut().map(|p| &mut p.1).find(|p| p.serial == serial);
        let Some(p) = here.or(gone) else { return };
        if let Some(kept) = kept {
            p.kept = kept;
        }
        let (Some(who), Some(l)) = (p.who, &mut self.lasting) else { return };
        let more = now.saturating_sub(std::mem::replace(&mut p.since, now)) as f64 / 1e6;
        let kept = &p.kept;
        l.people.note(who, |q| {
            q.played += more;
            q.last = today();
            if q.kept != *kept {
                q.kept = kept.clone();
            }
            if spot.is_some() {
                q.place = spot;
            }
        });
    }
    /// Jemanden so lange nicht mehr hereinlassen, 0 = nie mehr. Hinausgeworfen ist er damit noch nicht
    pub(super) fn bar(&mut self, who: Who, secs: u64, why: &str, by: &str) {
        let Some(l) = &mut self.lasting else { return };
        let Some(s) = self.role.serve() else { return };
        let seat = self.players.iter().position(|p| p.as_ref().is_some_and(|p| p.who == Some(who)));
        let house = seat.and_then(|k| s.door.house(k));
        let until = if secs == 0 { 0 } else { today().saturating_add(secs) };
        let ban = Ban { until, why: why.into(), by: by.into(), houses: house.iter().map(|h| spell(h)).collect() };
        s.door.folk.iter_mut().for_each(|f| f.bar(who, &ban.doors(), ban.bar()));
        l.people.note(who, |p| p.ban = Some(ban));
        l.wanted = true;
    }
    /// `net.kick` mit `ban`
    pub(in crate::net) fn bar_seat(&mut self, k: usize, secs: f64, why: &str) {
        if let Some(who) = self.players.get(k).and_then(|p| p.as_ref()?.who) {
            self.bar(who, secs.clamp(1.0, 1e10) as u64, why, "the game");
        }
    }
    pub(super) fn unbar(&mut self, who: Who) {
        let Some(l) = &mut self.lasting else { return };
        let doors = l.people.get(&who).and_then(|p| p.ban.as_ref()).map(Ban::doors).unwrap_or_default();
        l.people.note(who, |p| p.ban = None);
        l.wanted = true;
        if let Some(f) = self.role.serve().and_then(|s| s.door.folk.as_mut()) {
            f.pardon(&who, &doors);
        }
    }
    /// Alle Sperren sind aufgehoben
    pub(in crate::net) fn unbar_all(&mut self) {
        let Some(l) = &self.lasting else { return };
        let all: Vec<Who> = l.people.iter().filter(|p| p.1.ban.is_some()).map(|p| *p.0).collect();
        all.into_iter().for_each(|w| self.unbar(w));
    }
}

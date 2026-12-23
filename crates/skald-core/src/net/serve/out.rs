//! Was der Server verschickt: Stände für jeden nach seinem Budget und die Nachrichten der Skripte.
use super::super::{
    Net,
    letters::{Letter, SAY, STATE, mark, whole},
    own::Pin,
};
use crate::world::World;
use skald_net::{
    bits::Writer,
    share::{Eye, Value},
};

impl Net {
    /// Nach dem Schritt: Stand festhalten und verschicken, was jeder braucht
    pub(in crate::net) fn serve(&mut self, w: &World) {
        let (now, secs, send) = (self.now, self.stage.secs, 1.0 / self.rules.desc.send as f64);
        let figures: Vec<(usize, u32)> = self.crowd().filter_map(|(k, p)| Some((k, p.eyes()?))).collect();
        let seers = self.seers();
        let look = |k: usize| self.players[k].as_ref().filter(|p| p.now.dt > 0).map(|p| p.dir());
        let eye = |k| Eye { pos: self.eye_of(w, k).unwrap_or_default().0, look: look(k) };
        let eyes: Vec<_> = (0..self.players.len()).map(eye).collect();
        let Some(s) = self.role.serve() else { return };
        s.past.keep(w, &self.stage, self.rules.desc.rewind);
        if !seers.is_empty() {
            s.veil.look(w, &self.stage, &seers);
        }
        let ping = secs - s.pinged > 1.0;
        if secs + 1e-4 >= s.due {
            s.due = (s.due + send).max(secs - send * 0.5);
            self.stage.collect(w, &figures);
            if !seers.is_empty() {
                let hidden = self.stage.live.iter().filter(|l| self.stage.can_hide(l.1));
                let all: Vec<_> = hidden.map(|(id, l)| (l.net, s.veil.from(&self.stage, *id, l, &seers))).collect();
                all.into_iter().for_each(|(net, from)| self.stage.shelf.veil(net, from));
            }
            for k in 0..s.seats.len() {
                if !s.seats[k].ready {
                    continue;
                }
                for (n, t) in self.stage.kinds.iter().enumerate().skip(s.seats[k].kinds) {
                    let b = Letter::Kind(n as u32, t.clone()).write(&self.rules);
                    s.write(k, &b);
                }
                s.seats[k].kinds = self.stage.kinds.len();
                let gone = &self.stage.gone[s.seats[k].gone..];
                if !gone.is_empty() {
                    let b = Letter::Gone(gone.to_vec()).write(&self.rules);
                    s.write(k, &b);
                    s.seats[k].gone = self.stage.gone.len();
                }
                let figure = self.players[k].as_ref().and_then(|p| p.figure);
                let eye = eyes[k];
                let mut mine = Writer::new();
                mine.put(s.seats[k].queue.done.n, 32);
                let pin = figure.and_then(|f| Pin::of(w, f, &self.stage));
                mine.bit(pin.is_some());
                if let (Some(p), Some(f)) = (pin, figure) {
                    p.write(&mut mine, &self.stage, f);
                }
                let mine = mine.done();
                let (epoch, Some(c)) = (s.epoch, s.door.conn(k)) else { continue };
                let rate = c.pace.rate.min(self.rules.desc.budget as f64 * 1000.0) * send;
                let budget = (rate as usize).saturating_sub(c.backlog() / 4);
                // Was andere sagten, geht von dem ab, was die Leitung schafft
                let budget = budget.saturating_sub(std::mem::take(&mut s.seats[k].phone.bytes)).max(300);
                let Some(v) = &mut s.seats[k].view else { continue };
                for (tag, mut b) in v.pack(&self.stage.shelf, eye, &mine, budget) {
                    b.push(mark(STATE, epoch));
                    if let Some(c) = s.door.conn(k) {
                        c.card(Some(tag), b);
                    }
                }
            }
        }
        let level = |s: &super::Seat| !s.ready || s.gone == self.stage.gone.len();
        if self.stage.gone.len() > 4096 && s.seats.iter().all(level) {
            self.stage.tidy_gone();
            s.seats.iter_mut().for_each(|s| s.gone = self.stage.gone.len());
        }
        if ping {
            s.pinged = secs;
            for (k, p) in self.players.iter_mut().enumerate() {
                if let (Some(p), Some(c)) = (p, s.door.conn(k)) {
                    p.ping = c.rtt() as f32 / 1000.0;
                }
            }
            if let Some(i) = &mut s.door.info {
                // Wer sucht, will wissen, wie viele Menschen da sind: Testspieler machen Platz
                let players = self.players.iter().take(self.rules.desc.players).flatten();
                i.players = players.filter(|p| !p.bot).count() as u8;
                i.scene.clone_from(&self.scene);
            }
        }
        s.door.flush(&mut *s.line, now);
        if ping {
            self.choose_heir();
            self.tell_pings();
        }
    }
    /// Alles andere an der Liste der Mitspieler ändert sich selten und geht dann ganz hinaus
    fn tell_pings(&mut self) {
        let all = self.crowd().map(|(k, p)| (k, whole(p.ping))).collect();
        let b = Letter::Pings(all).write(&self.rules);
        let Some(s) = self.role.serve() else { return };
        for k in 0..s.seats.len() {
            if s.seats[k].ready {
                s.write(k, &b);
            }
        }
    }
    /// Nachricht an einen, oder an alle
    pub fn tell(&mut self, to: Option<&[usize]>, message: usize, args: Vec<Value>) {
        let m = &self.rules.messages[message];
        let Some(s) = self.role.serve() else { return };
        let mut b = Letter::Say { message, at: self.stage.shelf.now, args }.write(&self.rules);
        if !m.reliable {
            b.push(mark(SAY, s.epoch));
        }
        for k in 0..s.seats.len() {
            if !s.seats[k].ready || to.is_some_and(|t| !t.contains(&k)) {
                continue;
            }
            if m.reliable {
                s.write(k, &b);
            } else if let Some(c) = s.door.conn(k) {
                c.card(None, b.clone());
            }
        }
    }
}

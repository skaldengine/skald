//! Das Ende einer Verbindung: Das Spiel geht hier allein weiter, mit allem, was gerade dasteht.
use super::{Deed, Net, Orphan, Player, Role, follow::weigh, stage::Stage};
use crate::world::World;
use skald_net::{door::LEFT, share::Birth};

/// Wer das Fenster schließt, geht mit Absicht. Die anderen müssen nicht erst warten, ob er wiederkommt
impl Drop for Net {
    fn drop(&mut self) {
        self.hang_up();
    }
}
impl Net {
    /// Auflegen. Das Spiel geht hier allein weiter
    pub fn leave(&mut self) {
        self.hang_up();
        if !matches!(self.role, Role::Alone | Role::Roll(_)) {
            self.alone();
        }
    }
    /// Sich von allen verabschieden, mit denen es eine Verbindung gibt
    fn hang_up(&mut self) {
        let now = self.now;
        self.memory.hold(None);
        match &mut self.role {
            Role::Alone => {}
            Role::Serve(s) => s.door.close(LEFT, &mut *s.line, now),
            Role::Follow(f) => f.door.leave(&mut *f.line, now),
            Role::Roll(r) => r.close(LEFT, now),
        }
        self.hang_up_mates();
    }
    pub(super) fn alone(&mut self) {
        self.hang_up_mates();
        let orphan = match std::mem::replace(&mut self.role, Role::Alone) {
            Role::Follow(f) if f.here.is_some() => Some(Orphan { kinds: f.kinds, heir: false }),
            _ => None,
        };
        let led = orphan.is_some();
        // Wer nur zusah oder hier gar nicht mitspielte, bekommt jetzt den ersten Platz
        let stays = self.me.filter(|k| !self.is_watcher(*k));
        let here = self.locals();
        for k in 0..self.players.len() {
            let sits = Some(k) == stays || (here.iter().any(|l| l.0 == k) && !self.is_watcher(k));
            let taken = stays.is_none() && k == 0;
            if let Some(p) = self.players[k].take_if(|p| taken || (!sits && (led || !p.bot))) {
                let (why, n) = ("the game was closed".into(), p.serial);
                self.deeds.push(if led { Deed::Player(k, false, n) } else { Deed::Leave(k, why, n) });
                self.parted.push((k, p));
            }
        }
        let me = stays.unwrap_or(0);
        self.me = Some(me);
        self.players[me].get_or_insert_with(|| Player::new("Player 1"));
        self.deeds.extend(stays.is_none().then_some(Deed::Join(me)));
        self.settle_mates();
        self.orphan = orphan;
    }
    /// Der Server ist weg: Was hier steht, gehört jetzt diesem Programm
    pub(super) fn inherit(&mut self, w: &mut World) {
        let Some(Orphan { kinds, heir }) = self.orphan.take() else { return };
        // Auch was zuletzt zu fern war, um davon zu hören
        let far = std::mem::take(&mut self.stage.far);
        for (ent, h) in self.stage.live.iter().map(|(ent, l)| (*ent, l.heft)).chain(far) {
            w.lead2(ent, false);
            w.car_back(ent, false);
            if h.mass > 0.0 && w.get(ent).is_some_and(|e| e.char.is_none()) {
                weigh(w, ent, h.mass);
            }
            if let Some(e) = w.get_mut(ent).filter(|_| h.falls > 0.0) {
                e.falls = h.falls;
            }
        }
        self.stage.unhide(w);
        if heir {
            let dead = std::mem::take(&mut self.dead);
            self.stage.succeed(w, &kinds, dead);
            return self.turn_heads(w);
        }
        let old = std::mem::replace(&mut self.stage, Stage::new(&self.rules, w, true));
        self.stage.secs = old.secs;
        self.stage.state = old.state;
        for (ent, l) in old.live {
            if let Birth::Made(n) = l.birth
                && let Some(Some(d)) = kinds.get(n as usize)
            {
                self.stage.take_over(w, ent, l.sort, d.clone());
            }
            if let Some(n) = self.stage.live.get_mut(&ent).filter(|n| n.sort == l.sort) {
                (n.own, n.owner, n.figure) = (l.own, l.owner, l.figure);
            }
        }
    }
    /// Bis die anderen wieder da sind, blicken sie dorthin, wohin ihre Figuren blicken
    fn turn_heads(&mut self, w: &World) {
        let Some(s) = self.role.serve() else { return };
        for (seat, p) in s.seats.iter_mut().zip(&self.players) {
            let c = p.as_ref().and_then(|p| w.get(p.figure?)?.char.as_deref());
            seat.queue.done.yaw = c.map_or(0, |c| (c.yaw.rem_euclid(360.0) / 360.0 * 65536.0) as u32 as u16);
        }
    }
}

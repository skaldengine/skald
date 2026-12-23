//! Das Ende einer Verbindung: Das Spiel geht hier allein weiter, mit allem, was gerade dasteht.
use super::{Deed, Net, Player, Role, follow::weigh, stage::Stage};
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
    }
    pub(super) fn alone(&mut self) {
        let heir = match std::mem::replace(&mut self.role, Role::Alone) {
            Role::Follow(f) if f.here.is_some() => Some(f.kinds),
            _ => None,
        };
        let led = heir.is_some();
        // Wer nur zusah, bekommt jetzt den ersten Platz
        let stays = Some(*self.me.get_or_insert(0)).filter(|k| !self.is_watcher(*k));
        for k in 0..self.players.len() {
            if let Some(p) = self.players[k].take_if(|p| Some(k) != stays && (led || !p.bot)) {
                let (why, n) = ("the game was closed".into(), p.serial);
                self.deeds.push(if led { Deed::Player(k, false, n) } else { Deed::Leave(k, why, n) });
                self.parted.push((k, p));
            }
        }
        let me = stays.unwrap_or(0);
        self.me = Some(me);
        self.players[me].get_or_insert_with(|| Player::new("Player 1"));
        self.deeds.extend(stays.is_none().then_some(Deed::Join(me)));
        self.orphan = heir;
    }
    /// Der Server ist weg: Was hier steht, gehört jetzt diesem Programm
    pub(super) fn inherit(&mut self, w: &mut World) {
        let Some(kinds) = self.orphan.take() else { return };
        let old = std::mem::replace(&mut self.stage, Stage::new(&self.rules, w, true));
        self.stage.secs = old.secs;
        self.stage.state = old.state;
        for (ent, l) in old.live {
            if l.mass > 0.0 && w.get(ent).is_some_and(|e| e.char.is_none()) {
                weigh(w, ent, l.mass);
            }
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
}

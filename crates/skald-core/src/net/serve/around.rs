use super::{
    super::{Net, Role},
    veil::Seer,
};
use crate::{net::Player, world::World};
use glam::Vec3;

impl Net {
    pub fn eye_of(&self, w: &World, k: usize) -> Option<(Vec3, bool)> {
        let Role::Serve(s) = &self.role else { return None };
        let p = self.players.get(k)?.as_ref()?;
        let figure = p.figure.and_then(|f| w.get(f));
        let watched = p.watching.and_then(|f| w.get(f)).map(|e| (e.pos, false));
        let eye = || s.seats.get(k).filter(|s| s.ready).map(|s| (s.eye, false));
        watched.or(figure.map(|e| (e.pos, true))).or_else(eye)
    }
    pub(super) fn seers(&self) -> Vec<Seer> {
        if self.rules.plans.iter().all(|p| p.veil.is_none()) {
            return vec![];
        }
        self.crowd().filter_map(|(k, p)| self.seer(k, p)).collect()
    }
    fn seer(&self, seat: usize, p: &Player) -> Option<Seer> {
        let Role::Serve(s) = &self.role else { return None };
        if Some(seat) == self.me || p.bot {
            return None;
        }
        let cam = s.seats.get(seat).filter(|s| s.ready || s.with.is_some())?.eye;
        let heir = s.heir.is_some_and(|h| h.seat == seat);
        let all = p.sees_all || heir || (self.is_watcher(seat) && p.watching.is_none());
        Some(Seer { seat, figure: p.eyes(), cam, ping: p.ping, all })
    }
    pub fn reveal(&mut self, w: &World, ent: u32, secs: f64, seat: Option<usize>, near: f32) {
        let Some(at) = w.get(ent).map(|e| e.pos) else { return };
        let who = (0..self.players.len()).filter(|k| seat.is_none_or(|s| s == *k));
        let who: Vec<usize> = who
            .filter(|k| near.is_infinite() || self.eye_of(w, *k).is_some_and(|e| e.0.distance(at) <= near))
            .collect();
        let until = self.stage.secs + secs.clamp(0.0, 3600.0);
        if let Some(s) = self.role.serve() {
            if secs <= 0.0 {
                return s.veil.forget(ent);
            }
            who.into_iter().for_each(|k| s.veil.show(ent, k, until));
        }
    }
    pub fn known_to(&self, ent: u32) -> Vec<usize> {
        let all = self.crowd().map(|(k, _)| k);
        let from = match (&self.role, self.stage.live.get(&ent)) {
            (Role::Serve(s), Some(l)) if self.stage.can_hide(l) => s.veil.from(&self.stage, ent, l, &self.seers()),
            _ => 0,
        };
        all.filter(|k| from >> k & 1 == 0).collect()
    }
    pub fn knows(&self, k: usize, ent: u32) -> bool {
        let (Role::Serve(s), Some(l)) = (&self.role, self.stage.live.get(&ent)) else { return true };
        let seer = self.players.get(k).and_then(|p| self.seer(k, p.as_ref()?));
        !self.stage.can_hide(l) || seer.is_none_or(|x| s.veil.from(&self.stage, ent, l, &[x]) == 0)
    }
    pub fn see(&mut self, metres: Option<f32>) {
        if let Some(s) = self.role.serve() {
            s.veil.far = metres;
        }
    }
    pub(in crate::net) fn first_of(&self, k: usize) -> usize {
        if self.is_local(k) {
            return self.me.unwrap_or(k);
        }
        let Role::Serve(s) = &self.role else { return k };
        s.seats.get(k).and_then(|s| s.with).unwrap_or(k)
    }
    pub fn surround(&self, w: &mut World) {
        let all: Vec<_> = match &self.role {
            Role::Serve(_) => {
                let far = self.crowd().filter(|(k, _)| !self.is_local(*k));
                far.filter_map(|(k, _)| self.eye_of(w, k).map(|(p, stands)| (k, p, stands))).collect()
            }
            _ => vec![],
        };
        w.others.set(all.into_iter());
    }
}

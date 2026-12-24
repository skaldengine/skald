//! Ein Mitspieler wird zu dem, der entscheidet: Aus dem, was er gespiegelt hat, wird ein eigenes Regal. Alles behält
//! darin seine Nummer, damit bei den anderen nichts verschwindet und neu entsteht.
use super::{FINE, Rest, Stage};
use crate::{scene::EntityDesc, world::World};
use glam::Vec3;
use skald_net::share::{Birth, Shelf};
use std::collections::HashSet;

impl Stage {
    /// Außer Sicht, aber nicht tot
    pub fn hide(&mut self, w: &mut World, ent: u32) {
        if let Some(e) = w.get_mut(ent) {
            self.hidden.entry(ent).or_insert(e.visible);
            e.visible = false;
        }
    }
    /// Vergessen, was es nicht mehr gibt: Was fern war, kann mit seiner Zone gegangen sein
    pub fn tidy_far(&mut self, w: &World) {
        self.far.retain(|id, _| w.get(*id).is_some());
        self.hidden.retain(|id, _| w.get(*id).is_some());
    }
    /// Wieder in Sicht
    fn unveil(&mut self, w: &mut World, ent: u32) {
        if let (Some(was), Some(e)) = (self.hidden.remove(&ent), w.get_mut(ent)) {
            e.visible = was;
            e.char.iter_mut().for_each(|c| c.solid = true);
        }
    }
    /// Beim Mitspieler: Solange niemand sagt, wo es ist, ist es nirgends. Zurück kommt `on`
    pub fn veil(&mut self, w: &mut World, ent: u32, on: bool) -> bool {
        let Some(l) = self.live.get_mut(&ent) else { return on };
        let was = std::mem::replace(&mut l.veiled, on);
        if on {
            l.guess = false;
            self.hide(w, ent);
            if let Some(c) = w.get_mut(ent).and_then(|e| e.char.as_mut()) {
                (c.solid, c.slip, c.vel, c.want) = (false, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
            }
            w.hold(ent);
        } else if was {
            self.unveil(w, ent);
        }
        on
    }
    /// Hier entscheidet kein anderer mehr, wie weit man sieht
    pub fn unhide(&mut self, w: &mut World) {
        let veiled: Vec<u32> = self.live.iter().filter(|l| l.1.veiled).map(|l| *l.0).collect();
        for ent in veiled {
            self.veil(w, ent, false);
        }
        for (ent, was) in std::mem::take(&mut self.hidden) {
            if let Some(e) = w.get_mut(ent) {
                e.visible = was;
            }
        }
    }
    /// `kinds`: Beschreibungen des alten Servers, `dead`: Dinge aus Zonen, die es nicht mehr gibt
    pub fn succeed(&mut self, w: &mut World, kinds: &[Option<EntityDesc>], dead: HashSet<u32>) {
        let mut shelf = Shelf::new(self.rules.plans.clone(), FINE);
        self.state_id = shelf.add(self.rules.plans.len() - 1, Birth::State).unwrap_or(0);
        shelf.now = (self.secs * FINE).round() as u32 + 2;
        shelf.revive(self.live.values().map(|l| (l.net, l.sort, l.birth)));
        self.shelf = shelf;
        let text = |d: &Option<EntityDesc>| serde_json::to_string(d).unwrap_or_else(|_| "null".into());
        self.kinds = kinds.iter().map(text).collect();
        self.known = self.kinds.iter().enumerate().map(|(n, t)| (t.clone(), n as u32)).collect();
        // Wer später kommt, hat noch alles aus der Szene
        self.gone = (1..self.first).filter(|id| w.get(*id).is_none()).chain(dead).collect();
        self.taken = self.secs;
        for (ent, l) in &mut self.live {
            l.last = w.get(*ent).map_or(l.last, |e| e.pos);
            (l.rest, l.guess) = (Rest::default(), false);
        }
        w.others.births = Some(vec![]);
        w.follow_server(false);
        self.track_scene(w);
    }
}

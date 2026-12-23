//! Der Spiegel wird zur Welt: hinstellen, was der Server kennt, und fortnehmen, was es dort nicht mehr gibt.
use super::super::{
    Net,
    stage::{thing_of, zone_of},
};
use crate::world::{Body, World};
use glam::Vec3;
use skald_net::share::Birth;

impl Net {
    /// Dinge der Szene, die der Server entfernt hat
    pub(super) fn bury_dead(&mut self, w: &mut World) {
        for n in std::mem::take(&mut self.lost) {
            if let Some((zone, 0)) = zone_of(n) {
                // Beim Server kam die Zone neu, alles darin lebt wieder
                self.dead.retain(|d| zone_of(*d).is_none_or(|z| z.0 != zone));
                continue;
            }
            self.dead.extend(zone_of(n).map(|_| n));
            self.bury_one(w, n);
        }
    }
    fn bury_one(&mut self, w: &mut World, name: u32) {
        if let Some(id) = thing_of(w, name) {
            self.stage.forget(id);
            w.remove(id);
        }
    }
    /// Zonen kommen und gehen hier nicht genau dann, wenn sie es beim Server tun
    fn follow_zones(&mut self, w: &mut World) {
        for (zone, here) in w.others.zones.as_mut().map(std::mem::take).unwrap_or_default() {
            if here {
                let dead: Vec<u32> =
                    self.dead.iter().copied().filter(|n| zone_of(*n).unwrap_or_default().0 == zone).collect();
                dead.into_iter().for_each(|n| self.bury_one(w, n));
                if let Some(f) = self.role.follow() {
                    f.waiting.append(&mut f.away);
                }
                continue;
            }
            for id in self.stage.in_zone(zone) {
                let net = self.stage.forget(id).map(|l| l.net);
                if let Some(f) = self.role.follow() {
                    f.away.extend(net);
                }
            }
        }
    }
    pub(super) fn stand(&mut self, w: &mut World) {
        self.follow_zones(w);
        let Some(f) = self.role.follow() else { return };
        for (net, birth) in std::mem::take(&mut f.mirror.went) {
            f.waiting.remove(&net);
            f.away.remove(&net);
            let Some(ent) = self.stage.nets.get(&net).copied() else { continue };
            // Nach einer Unterbrechung ist dasselbe Ding oft schon wieder da
            if f.mirror.get(net).is_some_and(|c| c.birth == birth) {
                continue;
            }
            self.stage.forget(ent);
            match birth {
                Birth::Made(_) => w.remove(ent),
                // Nur zu weit weg
                _ => w.get_mut(ent).map_or((), |e| e.visible = false),
            }
        }
        f.waiting.extend(f.mirror.came.drain(..));
        for net in std::mem::take(&mut f.waiting) {
            let Some(c) = f.mirror.get(net) else { continue };
            let known = self.stage.nets.contains_key(&net);
            let (plan, birth) = (c.plan, c.birth);
            let ent = match birth {
                _ if known || birth == Birth::State => continue,
                Birth::Scene(n) => {
                    let ent = thing_of(w, n);
                    if ent.is_none() && zone_of(n).is_some() {
                        f.away.insert(net);
                        continue;
                    }
                    ent
                }
                Birth::Made(n) => match f.kinds.get(n as usize) {
                    None => {
                        f.waiting.insert(net);
                        continue;
                    }
                    Some(d) => d.as_ref().and_then(|d| w.spawn(d).ok()),
                },
                Birth::State => None,
            };
            let Some(ent) = ent.filter(|_| plan < self.rules.sorts.len()) else {
                log::warn!("net: something the server shares does not exist here");
                continue;
            };
            self.stage.enter(ent, net, plan, birth, Vec3::ZERO);
            rest(w, ent);
        }
    }
}
/// Einen losen Körper stilllegen: Hier bewegt ihn nur der Server
fn rest(w: &mut World, ent: u32) {
    let loose = |b: &Body| b.mass > 0.0;
    let Some(e) = w.get(ent) else { return };
    if e.body.as_ref().is_some_and(loose) {
        let on = e.body.as_ref().is_some_and(|b| b.on);
        let _ = w.collider(ent, false);
        if let Some(b) = w.get_mut(ent).and_then(|e| e.body.as_mut()) {
            b.mass = 0.0;
        }
        let _ = w.collider(ent, on);
    }
    if let Some(e) = w.get_mut(ent) {
        e.visible = true;
    }
}

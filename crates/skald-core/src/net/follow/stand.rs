//! Der Spiegel wird zur Welt: hinstellen, was der Server kennt, und fortnehmen, was es dort nicht mehr gibt.
use super::super::{
    Net,
    stage::{Heft, Name, thing_of, zone_of},
};
use super::hang::spare;
use crate::world::World;
use glam::Vec3;
use skald_net::share::Birth;

impl Net {
    /// Dinge der Szene, die der Server entfernt hat
    pub(super) fn bury_dead(&mut self, w: &mut World) {
        for n in std::mem::take(&mut self.lost) {
            if let Some((zone, 0)) = zone_of(n) {
                // Beim Server kam die Zone neu, alles darin lebt wieder
                self.dead.retain(|d| zone_of(*d).is_none_or(|z| z.0 != zone));
                self.heal_zone(zone);
                continue;
            }
            self.dead.extend(zone_of(n).map(|_| n));
            self.bury_one(w, n);
        }
    }
    fn bury_one(&mut self, w: &mut World, name: u32) {
        if let Some(id) = thing_of(w, name) {
            self.stage.forget(id);
            self.stage.far.remove(&id);
            spare(w, &self.stage, id);
            w.remove(id);
        }
    }
    /// Zonen kommen und gehen hier nicht genau dann, wenn sie es beim Server tun
    fn follow_zones(&mut self, w: &mut World) {
        let zones = w.others.zones.as_mut().map(std::mem::take).unwrap_or_default();
        self.stage.learn_homes(w, &zones);
        for (zone, here) in zones {
            if here {
                let dead: Vec<u32> =
                    self.dead.iter().copied().filter(|n| zone_of(*n).unwrap_or_default().0 == zone).collect();
                dead.into_iter().for_each(|n| self.bury_one(w, n));
                if let Some(f) = self.role.follow() {
                    f.waiting.append(&mut f.away);
                }
                self.stage.tidy_far(w);
                self.mark_zone(zone);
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
        let now = self.now;
        let Some(f) = self.role.follow() else { return };
        let mut went = std::mem::take(&mut f.mirror.went);
        if now < f.patience {
            f.absent.extend(went.drain(..));
        }
        // Dasselbe Ding ist wieder da, ein anderes trägt seine Nummer, oder es kommt nicht mehr
        f.absent.retain(|net, birth| match f.mirror.get(*net) {
            None if now < f.patience => true,
            Some(c) if c.birth == *birth => false,
            _ => {
                went.push((*net, *birth));
                false
            }
        });
        for (net, birth) in went {
            f.waiting.remove(&net);
            f.away.remove(&net);
            let Some(ent) = self.stage.nets.get(&net).copied() else { continue };
            // Nach einer Unterbrechung ist dasselbe Ding oft schon wieder da
            if f.mirror.get(net).is_some_and(|c| c.birth == birth) {
                continue;
            }
            // War es verborgen, stünde es sonst bei seiner Rückkehr da wie Luft
            self.stage.veil(w, ent, false);
            let heft = self.stage.forget(ent).map_or(Heft::default(), |l| l.heft);
            match birth {
                Birth::Made(_) => {
                    spare(w, &self.stage, ent);
                    w.remove(ent);
                }
                // Nur zu weit weg
                _ => {
                    self.stage.far.insert(ent, heft);
                    self.stage.hide(w, ent);
                }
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
            if let Birth::Made(_) = birth {
                w.others.made(ent);
            }
            // Zerbrach es, bevor es hier ankam?
            f.hurts.extend(f.scars.get(&Name::Net(net)).cloned());
            let new = rest(w, ent);
            // Wer schon einmal da war, steht seitdem still. Sein Gewicht ist das von damals
            let heft = self.stage.far.remove(&ent).unwrap_or(new);
            self.stage.live.entry(ent).and_modify(|l| l.heft = heft);
        }
    }
}
/// Einen losen Körper stilllegen: Hier bewegt ihn nur der Server. Rückgabe: wie er davor war
fn rest(w: &mut World, ent: u32) -> Heft {
    if let Some(v) = w.car_mut(ent) {
        v.led = true;
    }
    w.lead2(ent, true);
    let mass = w.get(ent).and_then(|e| e.body.as_ref()).map_or(0.0, |b| b.mass);
    if mass > 0.0 {
        weigh(w, ent, 0.0);
    }
    let mut falls = 0.0;
    if let Some(e) = w.get_mut(ent) {
        e.visible = true;
        // Ob es fällt, sagt dort der Server
        falls = std::mem::take(&mut e.falls);
    }
    Heft { mass, falls }
}
/// Einem Körper eine andere Masse geben, 0 = er steht fest
pub fn weigh(w: &mut World, ent: u32, mass: f32) {
    let on = w.get(ent).and_then(|e| e.body.as_ref()).is_some_and(|b| b.on);
    let _ = w.collider(ent, false);
    if let Some(b) = w.get_mut(ent).and_then(|e| e.body.as_mut()) {
        b.mass = mass;
    }
    let _ = w.collider(ent, on);
}

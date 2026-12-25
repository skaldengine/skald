//! Auf einmal zerstört: durch eine Druckwelle, oder weil ein Skript etwas zerfallen lässt.
use super::{NONE, Tear, gape::wider, holds};
use crate::{
    tally,
    world::{Blast, Entity, World},
};
use glam::Vec3;
use skald_asset::shatter::Bond;

/// So lange gleiten Stücke, die auf einmal zerfallen
const SLICK: f32 = 1.4;

impl World {
    /// Druckwelle: Jede Bindung spürt den Druck an ihrem Ort. Stoßen tut sie danach `Phys::blast`.
    pub(in crate::world) fn blast_wrecks(&mut self, b: &Blast) {
        let widest = |k: &String| self.models.get(k).map_or(0.0, |m| m.center.length() + m.radius);
        let most = self.wrecks.kinds.keys().map(widest).fold(0.0, f32::max) * 1.01;
        let near = |e: &Entity| {
            let far = b.radius + most * e.scale.abs().max_element() + 0.01;
            e.breaks && e.pos.distance_squared(b.pos) < far * far
        };
        let ids: Vec<u32> = self
            .entities
            .iter()
            .filter(|e| near(e))
            .filter(|e| {
                tally::add("asked whether a blast breaks it", 1);
                let r = self.wrecks.kinds.get(&e.model).and_then(|_| self.models.get(&e.model));
                r.is_some_and(|m| {
                    let mid = e.xform().transform_point3(m.center);
                    mid.distance(b.pos) < b.radius + m.radius * e.scale.max_element()
                })
            })
            .map(|e| e.id)
            .collect();
        for id in ids {
            if self.others.leads(self, id) {
                continue;
            }
            let Some(shards) = self.breakable(id).cloned() else { continue };
            let at = self.get(id).unwrap().xform();
            let whole = !self.wrecks.list.contains_key(&id);
            let over = |p: Vec3, x: &Bond| b.at(p).0 / holds(&shards, x).0;
            if whole && !shards.bonds.iter().any(|x| over(at.transform_point3(x.at), x) >= 1.0) {
                continue;
            }
            if !self.take_apart(id) {
                continue;
            }
            let w = self.wrecks.list.get_mut(&id).unwrap();
            let (mut tears, mut wide) = (vec![], false);
            for mut x in std::mem::take(&mut w.bonds) {
                let tear = w.tear(&x);
                let was = x.hurt;
                x.hurt += over(tear.at, &shards.bonds[x.of as usize]);
                wide |= wider(was, x.hurt);
                if x.hurt >= 1.0 { tears.push(tear) } else { w.bonds.push(x) }
            }
            if !tears.is_empty() {
                self.part(id);
                self.others.broke(id, Some((b.pos, Vec3::ZERO)));
                self.tell_break(id, &tears);
            } else if wide {
                self.others.cracked(id);
            }
        }
    }
    /// Alles auf einmal zerfallen lassen
    pub fn crumble(&mut self, id: u32) -> bool {
        if self.others.leads(self, id) || !self.take_apart(id) {
            return false;
        }
        let w = self.wrecks.list.get_mut(&id).unwrap();
        w.chips.iter_mut().for_each(|c| c.anchor = false);
        let bonds = std::mem::take(&mut w.bonds);
        let tears: Vec<Tear> = bonds.iter().map(|b| w.tear(b)).collect();
        self.part(id);
        self.untie_wreck(id);
        self.others.broke(id, None);
        self.tell_break(id, &tears);
        true
    }
    /// Nichts hält mehr aneinander
    pub(super) fn untie_wreck(&mut self, id: u32) {
        // Passgenaue Stücke blieben sonst aufeinander stehen wie eine Trockenmauer
        let w = self.wrecks.list.get_mut(&id).unwrap();
        w.slick = SLICK;
        w.clumps.iter().filter(|l| !l.dead).for_each(|l| self.phys.slip(l.body, 0.04));
        for (k, c) in w.chips.iter().enumerate().filter(|(_, c)| c.lump != NONE) {
            let to = Vec3::new(self.rng.range(-1.0, 1.0), self.rng.range(-0.3, 0.2), self.rng.range(-1.0, 1.0));
            self.phys.push_clump(w.clumps[c.lump as usize].body, to * c.mass * 1.4, w.spot(k), 1.5);
        }
    }
}

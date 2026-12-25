//! Was ein Gelenk verbindet, stößt nicht aneinander. rapier weiß das nur von losen Körpern. Feste Dinge hängen aber
//! an mitgeführten Körpern ohne Form, und ihre eigene Form gehört zu keinem Körper.
use super::{Phys, Tag};
use crate::phys::{nature, v};
use glam::Vec3;
use rapier3d::geometry::SolverFlags;
use rapier3d::prelude::*;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Wer einander nicht berührt
#[derive(Clone, Default)]
pub struct Apart {
    /// Nummern der Dinge, die kleinere zuerst
    pairs: HashSet<(u32, u32)>,
    /// Geschoss, das Ding, das es gerade durchschlägt, und wie lange noch
    pierce: Vec<(u32, u32, f32)>,
    /// Laufende Flächen, m/s in den Achsen ihres Dings
    pub(in crate::phys) belts: BTreeMap<u32, Vec3>,
    /// So tief ist etwas in weiches Gelände eingesunken, in Metern, siehe `mire.rs`
    pub(in crate::phys) sink: HashMap<ColliderHandle, f32>,
}
/// Hüllen von Nachbarn, die eben noch verbunden waren, stecken ein Stück ineinander. Tiefer als so viele m zählt das
/// nicht, sonst schleudert der Löser ganze Mauerstücke in die Luft, statt sie sacht zu trennen
const NESTED: f32 = 0.008;
/// So lange weichen gelöste Stücke einem Geschoss aus, s
const PIERCE: f32 = 0.12;

fn pair(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}
impl Apart {
    pub(in crate::phys) fn names(&self, id: u32) -> bool {
        self.pairs.iter().any(|p| p.0 == id || p.1 == id)
    }
}
impl PhysicsHooks for Apart {
    fn filter_contact_pair(&self, c: &PairFilterContext) -> Option<SolverFlags> {
        let id = |h: ColliderHandle| Tag::of(c.colliders[h].user_data).id;
        let (a, b) = (id(c.collider1), id(c.collider2));
        let free = |h: Option<RigidBodyHandle>| h.is_some_and(|h| c.bodies[h].is_dynamic());
        // Was noch in der Wand steckt, hält das Geschoss auf. Was es herausschlug, klemmte sonst im Loch
        let pierced = || {
            let hit = |x: u32, y: u32| self.pierce.iter().any(|p| (p.0, p.1) == (x, y));
            (hit(a, b) && free(c.rigid_body2)) || (hit(b, a) && free(c.rigid_body1))
        };
        let whole = |h: Option<RigidBodyHandle>, id: u32| match h.map_or(0, |h| c.bodies[h].user_data as u32) {
            0 => id,
            body => body,
        };
        let bodies = pair(whole(c.rigid_body1, a), whole(c.rigid_body2, b));
        (!self.pairs.contains(&pair(a, b)) && !self.pairs.contains(&bodies) && !pierced())
            .then_some(SolverFlags::default())
    }
    fn modify_solver_contacts(&self, c: &mut ContactModificationContext) {
        let of = |h: ColliderHandle| Tag::of(c.colliders[h].user_data);
        let (a, b) = (of(c.collider1), of(c.collider2));
        if !self.belts.is_empty() {
            let run = |t: Tag, h: ColliderHandle| self.belts.get(&t.id).map(|w| nature::turn(&c.colliders[h]) * *w);
            // Gemeint ist, wie schnell sich der zweite Körper über den ersten schieben soll
            let way = run(a, c.collider1).or_else(|| run(b, c.collider2).map(|w| -w));
            if let (Some(w), Some(m)) = (way, c.rigid_mut()) {
                m.solver_contacts.iter_mut().for_each(|p| p.tangent_velocity = v(w));
            }
        }
        if !self.sink.is_empty() && (a.id == 0 || b.id == 0) {
            // Kacheln des Geländes gehören zu keinem Körper
            let of = |soil: Option<RigidBodyHandle>, h: &ColliderHandle| {
                soil.is_none().then(|| self.sink.get(h)).flatten().copied()
            };
            let sunk = of(c.rigid_body1, &c.collider2).or_else(|| of(c.rigid_body2, &c.collider1));
            if let (Some(sunk), Some(m)) = (sunk, c.rigid_mut()) {
                m.solver_contacts.iter_mut().for_each(|p| p.dist += sunk);
            }
        }
        if a.id != b.id || a.part == 0 || b.part == 0 {
            return;
        }
        if let Some(m) = c.rigid_mut() {
            m.solver_contacts.iter_mut().for_each(|p| p.dist = p.dist.max(-NESTED));
        }
    }
}
impl Phys {
    /// Zwei Dinge auseinanderhalten. Eines muss lose sein.
    pub(super) fn part(&mut self, a: u32, b: u32) {
        if a == 0 || b == 0 || a == b || !self.apart.pairs.insert(pair(a, b)) {
            return;
        }
        self.ask([a, b]);
    }
    fn ask(&mut self, ids: [u32; 2]) {
        for h in ids.iter().filter_map(|i| self.bodies.get(i)) {
            for c in self.w.bodies[*h].colliders() {
                let c = &mut self.w.colliders[*c];
                let runs = self.apart.belts.contains_key(&Tag::of(c.user_data).id);
                let belt = if runs { ActiveHooks::MODIFY_SOLVER_CONTACTS } else { ActiveHooks::empty() };
                c.set_active_hooks(ActiveHooks::FILTER_CONTACT_PAIRS | belt);
            }
        }
    }
    /// Das Geschoss `a` fliegt durch, was es aus `b` herausgeschlagen hat
    pub(in crate::phys) fn pierce(&mut self, a: u32, b: u32) {
        self.apart.pierce.retain(|p| (p.0, p.1) != (a, b));
        self.apart.pierce.push((a, b, PIERCE));
        self.ask([a, a]);
    }
    pub(in crate::phys) fn age_pierce(&mut self, dt: f32) {
        self.apart.pierce.iter_mut().for_each(|p| p.2 -= dt);
        self.apart.pierce.retain(|p| p.2 > 0.0);
    }
    /// Nach dem Lösen eines Gelenks neu zählen, wer noch verbunden ist
    pub(super) fn recount(&mut self) {
        let of = |l: &super::Link| (l.apart && l.rest.is_none()).then(|| pair(l.a.id, l.b.id));
        self.apart.pairs = self.joints.list.values().filter_map(of).collect();
    }
}

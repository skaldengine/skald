//! Was ein Gelenk verbindet, stößt nicht aneinander. rapier weiß das nur von losen Körpern. Feste Dinge hängen aber
//! an mitgeführten Körpern ohne Form, und ihre eigene Form gehört zu keinem Körper.
use super::{Phys, Tag};
use rapier3d::geometry::SolverFlags;
use rapier3d::prelude::*;
use std::collections::HashSet;

/// Nummern der Dinge, die einander nicht berühren, die kleinere zuerst
#[derive(Default)]
pub struct Apart(HashSet<(u32, u32)>);

fn pair(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}
impl PhysicsHooks for Apart {
    fn filter_contact_pair(&self, c: &PairFilterContext) -> Option<SolverFlags> {
        let id = |h: ColliderHandle| Tag::of(c.colliders[h].user_data).id;
        (!self.0.contains(&pair(id(c.collider1), id(c.collider2)))).then_some(SolverFlags::default())
    }
}
impl Phys {
    /// Zwei Dinge auseinanderhalten. Eines muss lose sein.
    pub(super) fn part(&mut self, a: u32, b: u32) {
        if a == 0 || b == 0 || a == b || !self.apart.0.insert(pair(a, b)) {
            return;
        }
        for h in [a, b].iter().filter_map(|i| self.bodies.get(i)) {
            for c in self.w.bodies[*h].colliders() {
                self.w.colliders[*c].set_active_hooks(ActiveHooks::FILTER_CONTACT_PAIRS);
            }
        }
    }
    /// Nach dem Lösen eines Gelenks neu zählen, wer noch verbunden ist
    pub(super) fn recount(&mut self) {
        let of = |l: &super::Link| l.apart.then(|| pair(l.a.id, l.b.id));
        self.apart.0 = self.joints.list.values().filter_map(of).collect();
    }
}

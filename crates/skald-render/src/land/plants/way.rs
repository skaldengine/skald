//! Eine Stadt auf dem Land: Wo Straßen, Höfe und Häuser liegen, macht der Bewuchs Platz und kommt wieder, wenn sie gehen.
use super::{Key, Plants, RINGS};
use crate::{Plan, fields::Soil};
use glam::Vec2;

impl Key {
    /// Liegt etwas von diesem Stück in dem Rechteck?
    pub(super) fn meets(self, lo: Vec2, hi: Vec2) -> bool {
        // An einer Wand zählt auch, was von nebenan hineinragt
        let (a, b) = (self.lo() - 2.0, self.lo() + RINGS[self.ring as usize].0 + 2.0);
        b.cmpge(lo).all() && a.cmple(hi).all()
    }
}
impl Plants {
    /// Nur die Stücke um etwas Neues werden durchgesehen
    pub(super) fn give_way(&mut self, plan: Option<&Plan>) {
        let of = |p: Option<&Plan>| p.map(|p| (p.id, p.version));
        let (old, now) = (of(self.plan.as_ref()), of(plan));
        if now == old {
            return;
        }
        // `None`: ein anderer Plan, oder zu lange her
        let new = plan.zip(old).filter(|(p, o)| p.id == o.0).and_then(|(p, o)| p.opened(o.1));
        self.plan = plan.cloned();
        let mut soil = self.soil.lock().unwrap();
        for k in self.have.keys() {
            if new.as_ref().is_none_or(|all| all.iter().any(|a| k.meets(a.0, a.1))) {
                self.weed(&mut soil, *k);
            }
        }
    }
    /// Verbergen, was in diesem Stück gefällt ist oder im Weg steht, und zeigen, was wieder stehen darf
    pub(super) fn weed(&self, soil: &mut Soil, k: Key) {
        let gaps = self.gaps.get(&k).map_or(&[][..], |g| g);
        soil.weed(k.number(), |s| {
            let reach = self.sorts[s.kind as usize].reach;
            let free = || self.plan.as_ref().is_none_or(|t| t.free(Vec2::new(s.pos[0], s.pos[2]), reach));
            gaps.iter().all(|g| g.distance_squared(s.pos.into()) > 1e-3) && free() && (k.ring > 0 || self.whole(s.pos))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_piece_knows_whether_a_street_meets_it() {
        let k = Key { ring: 1, x: -1, z: 0 };
        let at = |x: f32, z: f32| k.meets(Vec2::new(x, z), Vec2::new(x + 3.0, z + 3.0));
        assert!(at(-20.0, 10.0) && at(1.0, 0.0) && !at(4.0, 0.0) && !at(-20.0, 40.0));
    }
}

//! Trümmer, die zur Ruhe kamen: Für das Netz der Wege sind sie Fels wie jeder andere, und was auf einem Bauwerk liegt,
//! lastet auf ihm.
use super::{Phys, Tag, g, pose, rock::Rock};
use glam::{Quat, Vec3};
use rapier3d::{parry::bounding_volume::BoundingVolume, prelude::*};
use std::collections::BTreeMap;

/// Steiler als so liegt nichts mehr auf etwas, es lehnt nur daran. Anteil der Richtung nach oben
const UPON: f32 = 0.35;
/// Mehr Trümmer übereinander zählt niemand
const MOST: usize = 500;

type Key = (u32, u32);
/// Ding eines liegenden Klumpens und der Quader, in dem er liegt
pub(super) type Heap = (u32, Vec3, Vec3);

impl Phys {
    /// Dieser lose Klumpen von `id` liegt still. Wege führen ab jetzt um ihn herum oder über ihn hinweg
    pub fn lay_down(&mut self, h: RigidBodyHandle, id: u32) {
        let key = h.into_raw_parts();
        let Some(b) = self.w.bodies.get(h).filter(|_| !self.heaps.contains_key(&key)) else { return };
        let all = b.colliders().iter().filter_map(|c| self.w.colliders.get(*c)).map(|c| c.compute_aabb());
        if let Some(b) = all.reduce(|a, b| a.merged(&b)) {
            let (low, high) = (g(b.mins), g(b.maxs));
            self.heaps.insert(key, (id, low, high));
            self.mark(id, low, high);
        }
    }
    /// Er bewegt sich wieder oder verschwindet: Wo er lag, ist frei
    pub fn pick_up(&mut self, h: RigidBodyHandle) {
        if let Some((id, low, high)) = self.heaps.remove(&h.into_raw_parts()) {
            self.mark(id, low, high);
        }
    }
    pub(super) fn heap_rocks(&self) -> impl Iterator<Item = Rock> {
        self.heaps.iter().flat_map(move |(k, (id, ..))| {
            let id = *id;
            let own = self.w.bodies.get(RigidBodyHandle::from_raw_parts(k.0, k.1)).map(|b| b.colliders());
            own.unwrap_or_default().iter().filter_map(move |c| Some(Rock::of(id, self.w.colliders.get(*c)?)))
        })
    }
    /// Einen Klumpen genau so hinlegen, ohne Schwung
    pub fn put_clump(&mut self, h: RigidBodyHandle, (p, q): (Vec3, Quat)) {
        let Some(b) = self.w.bodies.get_mut(h).filter(|_| p.is_finite() && q.is_normalized()) else { return };
        b.set_position(pose(p, q), true);
        b.set_linvel(super::V::ZERO, true);
        b.set_angvel(super::V::ZERO, true);
        for c in b.colliders().to_vec() {
            if let Some(c) = self.w.colliders.get_mut(c) {
                let place = c.position_wrt_parent().copied().unwrap_or_default();
                c.set_position(pose(p, q) * place);
            }
        }
    }
    /// Wie viel kg an Losem auf jedem stehenden Stück dieses Dings liegen, mit allem, was darauf liegt. Stücke zählen
    /// von 1 an
    pub(crate) fn laid_on(&self, id: u32) -> BTreeMap<u32, f32> {
        let mut out = BTreeMap::new();
        let Some(ruin) = self.ruins.get(&id).and_then(|h| self.w.bodies.get(*h)) else { return out };
        // Lose Körper direkt darauf und die Stücke, die sie berühren
        let mut first: BTreeMap<Key, Vec<u32>> = BTreeMap::new();
        for c in ruin.colliders() {
            let Some(part) = self.w.colliders.get(*c).map(|c| Tag::of(c.user_data).part) else { continue };
            self.upon(*c).into_iter().for_each(|k| first.entry(k).or_default().push(part));
        }
        let mut seen: std::collections::BTreeSet<Key> = first.keys().copied().collect();
        for (k, parts) in &first {
            let (mut todo, mut kg) = (vec![*k], 0.0);
            while let Some((a, b)) = todo.pop() {
                let Some(b) = self.w.bodies.get(RigidBodyHandle::from_raw_parts(a, b)) else { continue };
                kg += b.mass();
                for k in b.colliders().iter().flat_map(|c| self.upon(*c)) {
                    if seen.len() < MOST && seen.insert(k) {
                        todo.push(k);
                    }
                }
            }
            parts.iter().for_each(|p| *out.entry(*p).or_default() += kg / parts.len() as f32);
        }
        out
    }
    /// Lose Körper, die auf dieser Form liegen, geordnet
    fn upon(&self, c: ColliderHandle) -> Vec<Key> {
        let pairs = self.w.narrow_phase.contact_pairs_with(c).filter(|p| p.has_any_active_contact());
        let mut out: Vec<Key> = pairs
            .filter_map(|p| {
                let (other, way) = if p.collider1 == c { (p.collider2, 1.0) } else { (p.collider1, -1.0) };
                let up = p.manifolds().iter().map(|m| g(m.data.normal).y * way).fold(f32::MIN, f32::max);
                let h = self.w.colliders.get(other)?.parent()?;
                (up > UPON && self.w.bodies.get(h)?.is_dynamic()).then(|| h.into_raw_parts())
            })
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::{NewClump, Shells, tests::boxed};
    use super::*;
    use crate::scene::ColliderDesc;
    use skald_asset::shatter::{Shard, Shards};

    fn stone(x: f32) -> Shard {
        let hull = (0..8).map(|k| Vec3::new((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32) - 0.5).collect();
        Shard { hull, mid: Vec3::new(x, 0.5, 0.0), volume: 1.0, ..Default::default() }
    }
    #[test]
    fn a_floor_feels_what_lies_on_it_and_what_lies_on_that() {
        let s = Shards { pieces: vec![stone(0.0), stone(3.0)], ..Default::default() };
        let (shells, mut p) = (Shells::new(&s), Phys::default());
        let chips: Vec<_> = (0u32..).zip(&s.pieces).map(|(k, x)| (k, x.mid, 100.0)).collect();
        let (at, vel, spin) = ((Vec3::ZERO, Quat::IDENTITY), Vec3::ZERO, Vec3::ZERO);
        let (chips, shells, scale) = (&chips[..], &shells, Vec3::ONE);
        p.add_clump(&NewClump {
            id: 5,
            at,
            vel,
            spin,
            fixed: true,
            chips,
            shells,
            scale,
            kind: 0,
            layer: "",
            kinds: &[],
        });
        let d = ColliderDesc { shape: "box".into(), size: vec![0.2, 0.2, 0.2], ..Default::default() };
        for (id, y) in [(7, 1.2), (8, 1.61)] {
            p.dynamic(id, &d, "", Vec3::Y * y, Quat::IDENTITY, Vec3::ONE, 40.0).unwrap();
        }
        (0..60).for_each(|_| p.step(1.0 / 60.0, |_, _, _| {}));
        let on = p.laid_on(5);
        assert!(on.len() == 1 && (on[&1] - 80.0).abs() < 0.1, "{on:?}");
    }
    #[test]
    fn rubble_at_rest_is_in_the_way_until_it_moves_again() {
        let s = Shards { pieces: vec![stone(0.0)], ..Default::default() };
        let (shells, mut p) = (Shells::new(&s), Phys::default());
        boxed(&mut p, 1, Vec3::NEG_Y, Vec3::new(9.0, 1.0, 9.0));
        p.listen();
        let (at, vel, spin) = ((Vec3::ZERO, Quat::IDENTITY), Vec3::ZERO, Vec3::ZERO);
        let (chips, shells, scale) = (&[(0, s.pieces[0].mid, 200.0)][..], &shells, Vec3::ONE);
        let (h, _) = p.add_clump(&NewClump {
            id: 5,
            at,
            vel,
            spin,
            fixed: false,
            chips,
            shells,
            scale,
            kind: 0,
            layer: "",
            kinds: &[],
        });
        assert!(p.rocks().len() == 1 && p.take_touched().is_empty());
        p.put_clump(h, (Vec3::X * 4.0, Quat::IDENTITY));
        p.lay_down(h, 5);
        let r = p.rocks();
        assert!(r.len() == 2 && r[1].id == 5 && r[1].low.x > 3.4 && p.take_touched().len() == 1);
        p.pick_up(h);
        assert_eq!((p.rocks().len(), p.take_touched().len()), (1, 1));
        p.lay_down(h, 5);
        p.drop_clump(h);
        assert_eq!((p.rocks().len(), p.take_touched().len()), (1, 2));
    }
}

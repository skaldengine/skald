//! Was von Zerbrochenem noch steht. Für das Netz der Wege ist jedes Stück darin ein Fels wie jeder andere, und durch
//! ein Loch in der Mauer führt ein Weg. Gerechnetes Wasser läuft dort hinaus.
use super::{Phys, g, rock::Rock};
use rapier3d::prelude::*;

impl Phys {
    /// Der stehende Rest eines Dings
    pub(super) fn stands(&mut self, id: u32, h: RigidBodyHandle) {
        self.ruins.insert(id, h);
        self.tell_ruin(id, h, None);
    }
    pub(super) fn gone(&mut self, h: RigidBodyHandle) {
        let Some(id) = self.ruins.iter().find(|r| *r.1 == h).map(|r| *r.0) else { return };
        self.tell_ruin(id, h, None);
        self.ruins.remove(&id);
    }
    /// Wer zuhört, erfährt, wo Stücke dazukamen oder fehlen: `some` oder alle dieses Körpers
    pub(super) fn tell_ruin(&mut self, id: u32, h: RigidBodyHandle, some: Option<&[ColliderHandle]>) {
        let Some(b) = self.w.bodies.get(h) else { return };
        let all = some.unwrap_or(b.colliders()).iter().filter_map(|c| self.w.colliders.get(*c));
        if let Some(b) = all.map(|c| c.compute_aabb()).reduce(|a, b| a.merged(&b)) {
            let (low, high) = (g(b.mins), g(b.maxs));
            self.touched.push((low, high));
            self.shaken.push((low, high));
            if let Some(list) = &mut self.stirred {
                list.push((id, low, high));
            }
        }
    }
    /// Alle stehenden Stücke, nach Dingen geordnet
    pub(super) fn ruin_rocks(&self) -> impl Iterator<Item = Rock> {
        let of = move |(id, h): (&u32, &RigidBodyHandle)| {
            let id = *id;
            let own = self.w.bodies.get(*h).map(|b| b.colliders()).unwrap_or_default();
            own.iter().filter_map(move |c| Some(Rock::of(id, self.w.colliders.get(*c)?)))
        };
        self.ruins.iter().flat_map(of)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{NewClump, Phys, Shells};
    use glam::{Quat, Vec3};
    use skald_asset::shatter::{Shard, Shards};

    #[test]
    fn a_hole_in_a_wall_is_told_and_no_longer_solid() {
        let corners = |x: f32| (0..8).map(move |k| Vec3::new(x + (k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32));
        let shard = |x: f32| {
            let hull: Vec<Vec3> = corners(x).map(|p| p - Vec3::new(x + 0.5, 0.5, 0.5)).collect();
            Shard { hull, mid: Vec3::new(x + 0.5, 0.5, 0.5), volume: 1.0, ..Default::default() }
        };
        let s = Shards { pieces: vec![shard(0.0), shard(1.0), shard(2.0)], ..Default::default() };
        let (shells, mut p) = (Shells::new(&s), Phys::default());
        p.listen();
        let chips: Vec<_> = (0u32..).zip(&s.pieces).map(|(k, x)| (k, x.mid, 100.0)).collect();
        let (at, vel, spin) = ((Vec3::ZERO, Quat::IDENTITY), Vec3::ZERO, Vec3::ZERO);
        let new =
            NewClump { id: 5, at, vel, spin, fixed: true, chips: &chips, shells: &shells, scale: Vec3::ONE, kind: 0 };
        let (h, own) = p.add_clump(&new);
        assert_eq!((p.rocks().len(), p.take_touched().len()), (3, 1));
        p.touched.clear();
        p.split_clump(h, &own[1..2], 5);
        assert!(p.touched.len() == 1 && p.touched[0].0.x > 0.9 && p.touched[0].1.x < 2.1, "water has to look there");
        let t = p.take_touched();
        assert!(t.len() == 1 && t[0].1.x > 0.9 && t[0].2.x < 2.1, "{t:?}");
        let left = p.rocks();
        assert!(left.len() == 2 && left.iter().all(|r| r.high.x < 1.1 || r.low.x > 1.9));
        p.drop_clump(h);
        assert_eq!((p.rocks().len(), p.take_touched().len()), (0, 1));
    }
}

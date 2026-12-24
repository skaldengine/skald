//! Was von Zerbrochenem noch steht. Für das Netz der Wege ist jedes Stück darin ein Fels wie jeder andere, und durch
//! ein Loch in der Mauer führt ein Weg. Gerechnetes Wasser läuft dort hinaus.
use super::{
    Phys, g, pose,
    rock::Rock,
    sane::{sound, sound_turn},
};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;

impl Phys {
    /// Der stehende Rest eines Dings
    pub(super) fn stands(&mut self, id: u32, h: RigidBodyHandle) {
        self.ruins.insert(id, h);
        self.tell_ruin(id, h, None);
    }
    pub(super) fn gone(&mut self, h: RigidBodyHandle) {
        self.pick_up(h);
        let Some(id) = self.ruins.iter().find(|r| *r.1 == h).map(|r| *r.0) else { return };
        self.tell_ruin(id, h, None);
        self.ruins.remove(&id);
    }
    /// Wer zuhört, erfährt, wo Stücke dazukamen oder fehlen: `some` oder alle dieses Körpers
    pub(super) fn tell_ruin(&mut self, id: u32, h: RigidBodyHandle, some: Option<&[ColliderHandle]>) {
        let Some(b) = self.w.bodies.get(h) else { return };
        let all = some.unwrap_or(b.colliders()).iter().filter_map(|c| self.w.colliders.get(*c));
        if let Some(b) = all.map(|c| c.compute_aabb()).reduce(|a, b| a.merged(&b)) {
            self.mark(id, g(b.mins), g(b.maxs));
        }
    }
    /// Das Ding steht jetzt hier: Was von ihm noch steht, kommt mit. Lose Trümmer bleiben liegen
    pub fn move_ruin(&mut self, id: u32, p: Vec3, q: Quat) {
        let Some(h) = self.ruins.get(&id).copied() else { return };
        let to = pose(p, q);
        if self.w.bodies.get(h).is_none_or(|b| *b.position() == to) {
            return;
        }
        if !sound("a new place of", id, &[p]) || !sound_turn(q) {
            return;
        }
        self.tell_ruin(id, h, None);
        let Some(b) = self.w.bodies.get_mut(h) else { return };
        b.set_position(to, false);
        for c in b.colliders().to_vec() {
            let Some(x) = self.w.colliders.get_mut(c) else { continue };
            let place = x.position_wrt_parent().copied().unwrap_or_default();
            x.set_position(to * place);
            // Figuren tasten noch in diesem Bild danach
            let bounds = x.compute_aabb();
            self.w.broad_phase.set_aabb(&self.w.integration_parameters, c, bounds);
        }
        self.tell_ruin(id, h, None);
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
        let (chips, shells, scale, layer) = (&chips[..], &shells, Vec3::ONE, "");
        let new = NewClump { id: 5, at, vel, spin, fixed: true, chips, shells, scale, kind: 0, layer, kinds: &[] };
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

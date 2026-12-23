//! Feste Körper von einer Welt in eine andere tragen, ohne ihre Form neu zu rechnen.
use super::{Phys, Tag, layer::DECK, pose};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;

/// Fertige Form an ihrer Stelle
pub struct Solid {
    shape: SharedShape,
    at: Pose,
    groups: InteractionGroups,
    kind: u16,
}
impl Phys {
    pub fn solid_of(&self, id: u32) -> Option<Solid> {
        let c = self.w.colliders.get(*self.fixed.get(&id)?)?;
        let kind = Tag::of(c.user_data).kind;
        Some(Solid { shape: c.shared_shape().clone(), at: *c.position(), groups: c.collision_groups(), kind })
    }
    pub fn put_solid(&mut self, id: u32, s: Solid, by: Vec3) {
        let at = pose(by, Quat::IDENTITY) * s.at;
        let c = ColliderBuilder::new(s.shape)
            .position(at)
            .user_data(Tag::new(id, 0, s.kind).pack())
            .friction(0.8)
            .collision_groups(if self.is_deck(id) { DECK } else { s.groups });
        self.fixed.insert(id, self.w.insert_collider(c, None));
        self.touch(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::ColliderDesc;
    #[test]
    fn solids_move_between_worlds() {
        let (mut a, mut b) = (Phys::default(), Phys::default());
        let d = ColliderDesc { shape: "box".into(), size: vec![1.0; 3], offset: Vec3::Y, ..Default::default() };
        a.fixed(3, &d, "", Vec3::X, Quat::from_rotation_y(0.5), Vec3::ONE).unwrap();
        b.put_solid(9, a.solid_of(3).unwrap(), Vec3::new(10.0, 2.0, 0.0));
        b.step(0.016, |_, _, _| {});
        let h = b.ray(Vec3::new(11.0, 9.0, 0.0), Vec3::NEG_Y, 20.0, None).unwrap();
        assert!((h.pos.y - 4.0).abs() < 1e-3 && h.entity == 9);
    }
}

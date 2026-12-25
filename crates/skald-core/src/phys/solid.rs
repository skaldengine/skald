//! Feste Körper von einer Welt in eine andere tragen, ohne ihre Form neu zu rechnen.
use super::{
    Phys,
    layer::{DECK, FIXED},
    pose,
};
use crate::scene::ColliderDesc;
use glam::{Quat, Vec3};
use rapier3d::prelude::*;

/// Fertige Form an ihrer Stelle
pub struct Solid {
    shape: SharedShape,
    at: Pose,
    groups: InteractionGroups,
}
impl Phys {
    /// Alles, was zu diesem Ding gehört, auch seine schlaffen Glieder
    pub fn remove(&mut self, id: u32) {
        self.drop_limbs(id);
        self.clear(id);
    }
    /// Nur der Körper des Dings. Fällt es gerade als Figur, liegen seine Glieder weiter da
    pub fn clear(&mut self, id: u32) {
        if let Some(h) = self.men.remove(&id) {
            self.w.remove_body(h);
        }
        self.touch(id);
        self.drop_flesh(id);
        self.hulls.remove(&id);
        if let Some(h) = self.bodies.remove(&id) {
            self.w.remove_body(h);
        }
        self.apart.belts.remove(&id);
        if let Some(h) = self.fixed.remove(&id) {
            self.w.remove_collider(h);
        }
        self.leave(id);
    }
    pub fn solid_of(&self, id: u32) -> Option<Solid> {
        let c = self.w.colliders.get(*self.fixed.get(&id)?)?;
        Some(Solid { shape: c.shared_shape().clone(), at: *c.position(), groups: c.collision_groups() })
    }
    /// `d` beschreibt ihn. Stoffe und Schichten zählt jede Welt selbst: Es gelten die Regeln dieser, und nur eine
    /// Schicht, die sie nicht kennt, behält ihre eigenen
    pub fn put_solid(&mut self, id: u32, s: Solid, d: &ColliderDesc, by: Vec3) {
        let at = pose(by, Quat::IDENTITY) * s.at;
        let own = self.rules.groups(&d.layer, FIXED).unwrap_or(s.groups);
        let groups = if self.is_deck(id) { DECK } else { own };
        let c = self.coat(ColliderBuilder::new(s.shape).position(at), d, id, FIXED).collision_groups(groups);
        self.fixed.insert(id, self.w.insert_collider(c, None));
        self.set_belt(id, d.belt);
        self.touch(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        phys::{Rules, Tag},
        scene::PhysicsDesc,
    };
    #[test]
    fn solids_move_between_worlds() {
        let (mut a, mut b) = (Phys::default(), Phys::default());
        let d = ColliderDesc { shape: "box".into(), size: vec![1.0; 3], offset: Vec3::Y, ..Default::default() };
        a.fixed(3, &d, "", Vec3::X, Quat::from_rotation_y(0.5), Vec3::ONE).unwrap();
        b.put_solid(9, a.solid_of(3).unwrap(), &d, Vec3::new(10.0, 2.0, 0.0));
        b.step(0.016, |_, _, _| {});
        let h = b.ray(Vec3::new(11.0, 9.0, 0.0), Vec3::NEG_Y, 20.0, None).unwrap();
        assert!((h.pos.y - 4.0).abs() < 1e-3 && h.entity == 9);
    }
    #[test]
    fn a_solid_obeys_the_world_it_comes_to() {
        let world = |all: &[&str]| {
            let layers = all.iter().map(|n| (n.to_string(), vec!["fixed".to_string()])).collect();
            Phys::new(Rules::new(&PhysicsDesc { layers, ..Default::default() }).unwrap())
        };
        let (mut a, mut b, mut c) = (world(&["ghost"]), world(&["air", "ghost"]), world(&[]));
        let d = ColliderDesc {
            shape: "box".into(),
            size: vec![1.0; 3],
            material: "ice".into(),
            layer: "ghost".into(),
            friction: Some(0.05),
            bounce: Some(0.5),
            belt: Some(Vec3::X),
            ..Default::default()
        };
        // In der anderen Welt hat ein anderer Stoff diese Nummer
        b.rules.kind("wood");
        let at = (Vec3::ZERO, Quat::IDENTITY, Vec3::ONE);
        a.fixed(3, &d, "", at.0, at.1, at.2).unwrap();
        b.put_solid(9, a.solid_of(3).unwrap(), &d, Vec3::X);
        b.fixed(10, &d, "", at.0, at.1, at.2).unwrap();
        let of = |p: &Phys, id: u32| {
            let c = &p.w.colliders[p.fixed[&id]];
            (Tag::of(c.user_data).kind, c.collision_groups(), c.friction(), c.restitution(), p.belt(id).is_some())
        };
        assert_eq!(of(&b, 9), of(&b, 10), "a thing of a zone is not like one of the scene");
        c.put_solid(9, a.solid_of(3).unwrap(), &d, Vec3::X);
        assert_eq!(of(&c, 9).1, of(&a, 3).1);
    }
}

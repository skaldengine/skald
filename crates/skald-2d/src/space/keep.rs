//! Den Stand aller losen Körper festhalten und zurückholen, damit ein Spiel ein paar Schritte zurückspulen kann.
use super::{Link, One, Space, V};
use rapier2d::prelude::*;
use std::collections::BTreeMap;

/// Stand in einem Augenblick. Rechnet man von hier aus weiter, kommt immer dasselbe heraus
#[derive(Clone)]
pub struct KeptSpace {
    islands: IslandManager,
    broad: BroadPhaseBvh,
    narrow: NarrowPhase,
    bodies: RigidBodySet,
    shapes: ColliderSet,
    links: ImpulseJointSet,
    all: BTreeMap<u32, One>,
    loose: usize,
    ground: Vec<ColliderHandle>,
    joints: Vec<Link>,
    gravity: V,
}
impl Space {
    pub fn keep(&self) -> KeptSpace {
        let w = &self.w;
        KeptSpace {
            islands: w.islands.clone(),
            broad: w.broad_phase.clone(),
            narrow: w.narrow_phase.clone(),
            bodies: w.bodies.clone(),
            shapes: w.colliders.clone(),
            links: w.impulse_joints.clone(),
            all: self.all.clone(),
            loose: self.loose,
            ground: self.ground.clone(),
            joints: self.joints.clone(),
            gravity: w.gravity,
        }
    }
    /// Zurück zu einem gemerkten Stand. Er bleibt erhalten und lässt sich mehrmals holen
    pub fn go_back(&mut self, k: &KeptSpace) {
        let (k, w) = (k.clone(), &mut self.w);
        (w.islands, w.broad_phase, w.narrow_phase) = (k.islands, k.broad, k.narrow);
        (w.bodies, w.colliders, w.impulse_joints) = (k.bodies, k.shapes, k.links);
        // Sonst weckte `set_gravity` gleich alles, was schon liegt
        w.gravity = k.gravity;
        (self.all, self.loose, self.ground, self.joints) = (k.all, k.loose, k.ground, k.joints);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BodyDesc, JointDesc, JointKind, solid::Solid};
    use glam::Vec2;
    const DT: f32 = 1.0 / 60.0;
    #[test]
    fn the_same_steps_from_a_kept_state_give_the_same_bits() {
        let mut s = Space::new(30.0);
        s.set_ground(&[Solid::rect(Vec2::new(-9.0, -1.0), Vec2::new(9.0, 0.0))]);
        for i in 0..12u32 {
            let at = Vec2::new((i % 3) as f32 * 0.7, 1.0 + i as f32 * 0.8);
            s.add(1 + i, &BodyDesc::default(), at, i as f32, Vec2::ONE, true);
        }
        let d = JointDesc { kind: JointKind::Rope, a: "a".into(), at: Some([0.0, 12.0]), ..Default::default() };
        s.join(&d, [3, 0]).unwrap();
        let run = |s: &mut Space| {
            let mut out: Vec<[u32; 3]> = vec![];
            (0..80).for_each(|_| s.step(DT, |_, p, a| out.push([p.x, p.y, a].map(f32::to_bits))));
            out
        };
        run(&mut s);
        let kept = s.keep();
        let first = run(&mut s);
        // Was danach geschah, ist mit zurückgenommen
        s.remove(3);
        s.set_gravity(3.0);
        s.add(40, &BodyDesc::default(), Vec2::new(0.0, 9.0), 0.0, Vec2::ONE, true);
        for _ in 0..2 {
            s.go_back(&kept);
            assert!(s.has(3) && !s.has(40));
            s.set_gravity(30.0);
            assert!(run(&mut s) == first, "going back changes what happens next");
        }
    }
}

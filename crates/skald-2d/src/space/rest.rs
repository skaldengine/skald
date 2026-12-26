use super::{Space, pose, v};
use glam::Vec2;

impl Space {
    pub fn rest(&mut self, id: u32, off: bool, at: Vec2, angle: f32) {
        let Some(b) = self.all.get(&id).and_then(|o| self.w.bodies.get_mut(o.body)) else { return };
        if b.is_enabled() != off {
            return;
        }
        b.set_enabled(!off);
        b.set_linvel(v(Vec2::ZERO), !off);
        b.set_angvel(0.0, !off);
        b.set_position(pose(at, angle), !off);
        let here = |id: &u32| self.all.get(id).is_none_or(|o| self.w.bodies[o.body].is_enabled());
        for l in self.joints.iter().filter(|l| l.ids.contains(&id)) {
            let on = l.ids.iter().all(here);
            if let Some(j) = self.w.impulse_joints.get_mut(l.joint, true) {
                j.data.set_enabled(on);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BodyDesc, JointDesc, JointKind};

    #[test]
    fn a_body_that_rests_stays_where_it_is_and_hangs_on_its_rope_again() {
        let mut s = Space::new(30.0);
        let d = BodyDesc { size: [0.4, 0.4], ..Default::default() };
        s.add(1, &d, Vec2::X, 0.0, Vec2::ONE, true);
        s.add(2, &d, Vec2::X * 2.0, 0.0, Vec2::ONE, true);
        let rope = JointDesc { kind: JointKind::Rope, a: "a".into(), at: Some([0.0, 0.0]), ..Default::default() };
        let pair = JointDesc { kind: JointKind::Rope, a: "b".into(), b: "a".into(), ..Default::default() };
        s.join(&rope, [1, 0]).unwrap();
        s.join(&pair, [2, 1]).unwrap();
        let run = |s: &mut Space| {
            let mut seen = [None; 2];
            (0..60).for_each(|_| s.step(1.0 / 60.0, |id, p, _| seen[id as usize - 1] = Some(p)));
            seen
        };
        s.rest(1, true, Vec2::X, 0.0);
        s.rest(2, true, Vec2::X * 2.0, 0.0);
        assert_eq!((run(&mut s), s.boxes(1.0).count()), ([None; 2], 0));
        s.rest(2, false, Vec2::X * 2.0, 0.0);
        let [first, second] = run(&mut s);
        assert!(first.is_none() && second.unwrap().y < -5.0, "{second:?}");
        s.rest(2, true, Vec2::X * 2.0, 0.0);
        s.rest(1, false, Vec2::X, 0.0);
        s.rest(2, false, Vec2::X * 2.0, 0.0);
        assert_eq!(s.joined(), 2);
        let [first, second] = run(&mut s).map(Option::unwrap);
        assert!(first.length() < 1.2 && first.distance(second) < 1.2, "{first} {second}");
    }
}

//! Gelenke zwischen losen Körpern, anderen Dingen und Stellen der Welt.
use super::{Space, g, v};
use crate::{JointDesc, JointKind};
use anyhow::{Result, ensure};
use glam::Vec2;
use rapier2d::prelude::*;

/// Ein Gelenk zwischen zwei Dingen
#[derive(Clone)]
pub(super) struct Link {
    pub desc: JointDesc,
    pub joint: ImpulseJointHandle,
    pub ids: [u32; 2],
    /// Stelle der Welt, an der es hängt
    anchor: Option<RigidBodyHandle>,
}
impl Space {
    /// `ids`: die beiden Dinge, das zweite 0 für eine Stelle der Welt
    pub fn join(&mut self, d: &JointDesc, ids: [u32; 2]) -> Result<()> {
        let a = self.all.get(&ids[0]);
        ensure!(a.is_some_and(|a| a.loose), "joint: '{}' is not a loose body", d.a);
        let a = a.unwrap().body;
        let (b, anchor) = match ids[1] {
            0 => {
                let at = RigidBodyBuilder::fixed().translation(v(d.at.unwrap_or_default().into()));
                let b = self.w.insert_body(at);
                (b, Some(b))
            }
            id => {
                ensure!(self.all.contains_key(&id), "joint: '{}' has no body", d.b);
                (self.all[&id].body, None)
            }
        };
        let (pa, pb) = (self.w.bodies[a].position().to_owned(), self.w.bodies[b].position().to_owned());
        let (la, lb) = (v(d.at_a.into()), v(d.at_b.into()));
        let far = (g(pa.transform_point(la)) - g(pb.transform_point(lb))).length();
        let long = d.length.unwrap_or(far).max(0.01);
        let j: GenericJoint = match d.kind {
            JointKind::Hinge => {
                let mut j = RevoluteJointBuilder::new().local_anchor1(lb).local_anchor2(la);
                if let Some(l) = d.limits {
                    j = j.limits(l.map(f32::to_radians));
                }
                if d.motor != 0.0 {
                    j = j.motor_velocity(d.motor.to_radians(), 1.0).motor_max_force(d.force);
                }
                j.build().into()
            }
            JointKind::Rope => RopeJointBuilder::new(long).local_anchor1(lb).local_anchor2(la).build().into(),
            JointKind::Spring => {
                let j = SpringJointBuilder::new(long, d.stiffness, d.damping);
                j.local_anchor1(lb).local_anchor2(la).build().into()
            }
            JointKind::Weld => {
                let turn = pb.rotation.inverse() * pa.rotation;
                let to = Pose::from_parts(lb, turn);
                FixedJointBuilder::new().local_frame1(to).local_anchor2(la).build().into()
            }
            JointKind::Slide => {
                let mut j = PrismaticJointBuilder::new(v(Vec2::from(d.axis).normalize()));
                j = j.local_anchor1(lb).local_anchor2(la);
                if let Some(l) = d.limits {
                    j = j.limits(l);
                }
                if d.motor != 0.0 {
                    j = j.motor_velocity(d.motor, 1.0).motor_max_force(d.force);
                }
                j.build().into()
            }
        };
        let joint = self.w.insert_impulse_joint(b, a, j);
        self.joints.push(Link { desc: d.clone(), joint, ids, anchor });
        Ok(())
    }
    /// Gelenke dieses Dings lösen
    pub fn cut(&mut self, id: u32) {
        let all = std::mem::take(&mut self.joints).into_iter();
        let (gone, rest): (Vec<_>, Vec<_>) = all.partition(|j| j.ids.contains(&id));
        self.joints = rest;
        gone.into_iter().for_each(|j| self.loosen(j));
    }
    /// Hält dieses Gelenk der Szene noch?
    pub fn holds(&self, d: &JointDesc) -> bool {
        self.joints.iter().any(|j| j.desc == *d)
    }
    /// Nur dieses eine lösen
    pub fn release(&mut self, d: &JointDesc) {
        if let Some(i) = self.joints.iter().position(|j| j.desc == *d) {
            let j = self.joints.remove(i);
            self.loosen(j);
        }
    }
    /// So viele Gelenke halten gerade
    pub fn joined(&self) -> usize {
        self.joints.len()
    }
    /// Alle Gelenke lösen
    pub fn part(&mut self) {
        let all = std::mem::take(&mut self.joints);
        all.into_iter().for_each(|j| self.loosen(j));
    }
    fn loosen(&mut self, j: Link) {
        self.w.remove_impulse_joint(j.joint);
        if let Some(a) = j.anchor {
            self.w.remove_body(a);
        }
    }
    /// Enden aller Gelenke mit einem Bild
    pub fn lines(&self) -> impl Iterator<Item = (&JointDesc, Vec2, Vec2)> {
        self.joints.iter().filter(|j| !j.desc.sprite.is_empty()).filter_map(|l| {
            let (d, j) = (&l.desc, self.w.impulse_joints.get(l.joint)?);
            let end = |b, at: [f32; 2]| Some(g(self.w.bodies.get(b)?.position().transform_point(v(at.into()))));
            Some((d, end(j.body1(), d.at_b)?, end(j.body2(), d.at_a)?))
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::BodyDesc;
    #[test]
    fn a_rope_holds_and_leaves_nothing_behind() {
        let mut s = Space::new(30.0);
        s.add(1, &BodyDesc { size: [0.4, 0.4], ..Default::default() }, Vec2::X, 0.0, Vec2::ONE, true);
        let d = JointDesc { kind: JointKind::Rope, a: "a".into(), at: Some([0.0, 0.0]), ..Default::default() };
        s.join(&d, [1, 0]).unwrap();
        let mut far = 0.0f32;
        (0..200).for_each(|_| s.step(1.0 / 60.0, |_, p, _| far = far.max(p.length())));
        assert!(far < 1.1, "{far}");
        assert!(s.join(&d, [9, 0]).is_err());
        s.cut(1);
        assert_eq!((s.w.bodies.len(), s.w.impulse_joints.len()), (1, 0));
        s.join(&d, [1, 0]).unwrap();
        s.remove(1);
        assert_eq!(s.w.bodies.len(), 0);
        s.add(1, &BodyDesc::default(), Vec2::X, 0.0, Vec2::ONE, true);
        s.join(&d, [1, 0]).unwrap();
        assert!(s.holds(&d));
        s.release(&d);
        assert!(!s.holds(&d));
        s.join(&d, [1, 0]).unwrap();
        s.part();
        assert_eq!((s.joined(), s.w.bodies.len()), (0, 1));
    }
}

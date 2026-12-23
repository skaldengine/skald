//! Seile zur Laufzeit: länger und kürzer werden, durchtrennen, in zwei Hälften fallen.
use super::{LIN, Phys};
use crate::phys::seg_seg;
use glam::{Quat, Vec3};
use rapier3d::prelude::*;

impl Phys {
    /// Diese Gelenke sind Glieder eines Seils, `whole` hält dessen Enden zusammen, 0 = nichts hält sie
    pub fn tie_rope(&mut self, joints: &[u32], whole: u32) {
        for id in joints {
            if let Some(l) = self.joints.list.get_mut(id) {
                l.rope = Some(whole);
            }
        }
    }
    /// Ist ein Glied ab, hält auch vom Anfang zum Ende nichts mehr
    pub(super) fn part_rope(&mut self, rope: Option<u32>) {
        if let Some(whole) = rope.filter(|w| *w != 0) {
            self.unjoin(whole);
        }
    }
    /// Länge von Seil oder Feder in Metern, andere Gelenke haben keine
    pub fn joint_length(&self, id: u32) -> Option<f32> {
        let j = &self.w.impulse_joints.get(self.joints.list.get(&id)?.joint)?.data;
        if !j.coupled_axes.contains(LIN) {
            return None;
        }
        // Eine Feder zieht mit einem Motor, ein Seil hat eine Grenze
        let spring = j.motor(JointAxis::LinX).map(|m| m.target_pos);
        spring.or_else(|| j.limits(JointAxis::LinX).map(|l| l.max))
    }
    pub fn set_joint_length(&mut self, id: u32, m: f32) -> bool {
        let Some(l) = self.joints.list.get(&id) else { return false };
        let Some(j) = self.w.impulse_joints.get_mut(l.joint, true) else { return false };
        if !j.data.coupled_axes.contains(LIN) {
            return false;
        }
        let m = m.max(0.0);
        if j.data.motor(JointAxis::LinX).is_some() {
            j.data.motors[JointAxis::LinX as usize].target_pos = m;
        } else {
            j.data.set_limits(JointAxis::LinX, [0.0, m]);
        }
        true
    }
    /// Eine Klinge von `a` nach `b` trennt alle Glieder, die sie berührt. Gibt zurück, wie viele Gelenke ab sind.
    pub fn cut_ropes(&mut self, a: Vec3, b: Vec3, r: f32) -> usize {
        let hit = |l: &super::Link| {
            let j = self.w.impulse_joints.get(l.joint)?;
            let link = *self.w.bodies.get(j.body2())?.position();
            // Vom Gelenk bis ans andere Ende seines Glieds. Das letzte Gelenk sitzt schon dort, da zählt nur sein Ort
            let on = super::g(j.data.local_frame2.translation);
            let end = Vec3::new(on.x.abs(), on.y, on.z);
            let at = |p: Vec3| super::g((link * super::pose(p, Quat::IDENTITY)).translation);
            Some(seg_seg(a, b, at(on), at(end)).0 < r)
        };
        let all = self.joints.list.iter().filter(|e| e.1.rope.is_some() && hit(e.1).unwrap_or(false));
        let cut: Vec<u32> = all.map(|e| *e.0).collect();
        cut.iter().for_each(|id| self.unjoin(*id));
        cut.len()
    }
}

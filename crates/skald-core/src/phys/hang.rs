//! Was an einem Ding hing, hängt nach dem Bruch an dem Stück, an dem es festgemacht war.
use super::Phys;
use glam::Vec3;
use rapier3d::prelude::*;

/// Ein Gelenk, dessen Ding gerade in Stücke geht
pub struct Hung {
    id: u32,
    data: GenericJoint,
    other: RigidBodyHandle,
    /// Das Ding ist `a`, also der zweite Körper des Gelenks
    first: bool,
}

impl Phys {
    /// Vor dem Bruch: alle Gelenke am Ding `id` abnehmen
    pub fn unhang(&mut self, id: u32) -> Vec<Hung> {
        let mut out = vec![];
        for (n, l) in &mut self.joints.list {
            let first = l.a.id == id && l.a.bone.is_none();
            let last = l.b.id == id && l.b.bone.is_none();
            if !first && !last {
                continue;
            }
            if let Some(j) = self.w.impulse_joints.remove(l.joint, true) {
                let other = if first { j.body1() } else { j.body2() };
                out.push(Hung { id: *n, data: j.data, other, first });
            }
        }
        out
    }
    /// Danach: jedes Gelenk an das nächste Stück. `chips` sind die Stücke mit ihrer Mitte in den Achsen des Dings.
    pub fn hang(&mut self, all: Vec<Hung>, body: RigidBodyHandle, chips: &[(ColliderHandle, Vec3)]) {
        for h in all {
            let at = if h.first { h.data.local_frame2 } else { h.data.local_frame1 }.translation;
            let at = super::g(at);
            let far = |c: &&(ColliderHandle, Vec3)| c.1.distance_squared(at);
            let Some(chip) = chips.iter().min_by(|a, b| far(a).total_cmp(&far(b))) else { continue };
            let (b1, b2) = if h.first { (h.other, body) } else { (body, h.other) };
            let joint = self.w.insert_impulse_joint(b1, b2, h.data);
            if let Some(l) = self.joints.list.get_mut(&h.id) {
                l.joint = joint;
                l.chip[!h.first as usize] = Some(chip.0);
            }
        }
    }
    /// Stücke sind vom Klumpen `from` zu `to` gewechselt, ihre Gelenke gehen mit
    pub(super) fn rehang(&mut self, to: RigidBodyHandle, chips: &[ColliderHandle]) {
        for l in self.joints.list.values_mut() {
            for end in 0..2 {
                if !l.chip[end].is_some_and(|c| chips.contains(&c)) {
                    continue;
                }
                if let Some(j) = self.w.impulse_joints.remove(l.joint, true) {
                    let (b1, b2) = if end == 0 { (j.body1(), to) } else { (to, j.body2()) };
                    l.joint = self.w.insert_impulse_joint(b1, b2, j.data);
                }
            }
        }
    }
}

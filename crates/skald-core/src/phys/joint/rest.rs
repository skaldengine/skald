use super::{End, Phys, pose};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grab {
    pub end: End,
    pub at: (Vec3, Quat),
    pub by: (Vec3, Quat),
}

impl Phys {
    pub(super) fn joint_data(&self, id: u32) -> Option<&GenericJoint> {
        let l = self.joints.list.get(&id)?;
        match &l.rest {
            Some(j) => Some(j),
            None => self.w.impulse_joints.get(l.joint).map(|j| &j.data),
        }
    }
    pub(super) fn wake_data(&mut self, id: u32) -> Option<&mut GenericJoint> {
        let l = self.joints.list.get_mut(&id)?;
        match &mut l.rest {
            Some(j) => Some(j),
            None => self.w.impulse_joints.get_mut(l.joint, true).map(|j| &mut j.data),
        }
    }
    pub fn rest_joints(&mut self, off: impl Fn(u32) -> bool) {
        let mut any = false;
        for l in self.joints.list.values_mut().filter(|l| l.rest.is_none()) {
            let ends = [(l.a, l.chip[0]), (l.b, l.chip[1])];
            if !ends.iter().any(|(e, chip)| e.id != 0 && chip.is_none() && off(e.id)) {
                continue;
            }
            l.rest = self.w.remove_impulse_joint(l.joint);
            l.force = 0.0;
            any |= l.rest.is_some();
        }
        if any {
            self.recount();
        }
    }
    pub fn resting_joints(&self) -> Vec<(u32, [(End, bool); 2])> {
        let all = self.joints.list.iter().filter(|l| l.1.rest.is_some());
        all.map(|(id, l)| (*id, [(l.a, l.chip[0].is_some()), (l.b, l.chip[1].is_some())])).collect()
    }
    pub fn wake_joint(&mut self, id: u32, [a, b]: [Grab; 2]) {
        let Some(l) = self.joints.list.get(&id) else { return };
        let (chip, apart, Some(mut j)) = (l.chip, l.apart, l.rest) else { return };
        let mut hold = |g: &Grab, chip: Option<ColliderHandle>| match chip {
            Some(c) => self.w.colliders.get(c)?.parent(),
            None => Some(self.end(g.end, g.at)),
        };
        let (Some(ha), Some(hb)) = (hold(&a, chip[0]), hold(&b, chip[1])) else { return self.unjoin(id) };
        if ha == hb {
            return self.unjoin(id);
        }
        j.set_local_frame1(pose(b.by.0, b.by.1) * j.local_frame1);
        j.set_local_frame2(pose(a.by.0, a.by.1) * j.local_frame2);
        let joint = self.w.insert_impulse_joint(hb, ha, j);
        if let Some(l) = self.joints.list.get_mut(&id) {
            (l.a, l.b, l.joint, l.rest) = (a.end, b.end, joint, None);
        }
        if apart {
            self.part(a.end.id, b.end.id);
        }
    }
    /// Gelenke, deren Körper es nicht mehr gibt, vergessen
    pub(in crate::phys) fn sweep_joints(&mut self) {
        let j = &self.w.impulse_joints;
        let mut gone = vec![];
        self.joints.list.retain(|_, l| {
            let here = l.rest.is_some() || j.contains(l.joint);
            if !here {
                gone.push(l.rope);
            }
            here
        });
        if !gone.is_empty() {
            self.recount();
        }
        gone.into_iter().for_each(|r| self.part_rope(r));
        if !self.joints.pegs.is_empty() {
            let used: std::collections::BTreeSet<End> = self.joints.list.values().flat_map(|l| [l.a, l.b]).collect();
            self.drop_pegs(|e| !used.contains(e));
        }
    }
}

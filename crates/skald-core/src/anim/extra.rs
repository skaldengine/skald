use super::Animator;
use glam::Quat;

impl Animator {
    pub fn turn_bone(&mut self, b: usize, q: Quat, scale: f32) {
        let up = self.rig.parent[b];
        let base = if up < 0 { Quat::IDENTITY } else { self.global[up as usize].0 };
        self.global[b].0 = (base * q).normalize();
        self.skin_bone(b, scale);
    }
}

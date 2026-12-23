//! Einzelne Knochen nach der Haltung drehen, z. B. Augen.
use super::Animator;
use glam::Quat;

impl Animator {
    /// Knochen `b` um `q` gegen seinen Elternknochen drehen. Gilt bis zur nächsten Haltung.
    pub fn turn_bone(&mut self, b: usize, q: Quat, scale: f32) {
        let up = self.rig.parent[b];
        let base = if up < 0 { Quat::IDENTITY } else { self.global[up as usize].0 };
        self.global[b].0 = (base * q).normalize();
        self.skin_bone(b, scale);
    }
}

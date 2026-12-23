//! Aus der fertigen Haltung die Knochen für die Karte.
use super::{Animator, animator::Frame};
use glam::{Quat, Vec3};

impl Animator {
    /// Übrige Knochen hängen an ihren Eltern
    pub(super) fn hang_rest(&mut self, f: &Frame) {
        let rig = f.rig;
        for &b in &rig.loose {
            self.global[b] = if rig.parent[b] < 0 {
                (f.ry, f.i.pos + f.ry * (rig.bind[b] * f.i.scale))
            } else {
                let p = rig.parent[b] as usize;
                let (q, t) = self.global[p];
                (q, t + q * f.off(b, p))
            };
        }
    }
    pub(super) fn write_skin(&mut self, scale: f32) {
        (0..self.rig.bind.len()).for_each(|b| self.skin_bone(b, scale));
    }
    #[inline]
    pub(super) fn skin_bone(&mut self, b: usize, scale: f32) {
        let (q, p) = self.global[b];
        self.skin[b] = skin_bone(q, p, self.rig.bind[b], scale);
    }
}
/// Knochen für die Karte: Drehung, Verschiebung, Größe als duale Quaternion. `bind`: Ruhelage im Modell
#[inline]
pub(super) fn skin_bone(q: Quat, p: Vec3, bind: Vec3, scale: f32) -> [[f32; 4]; 3] {
    let t = p - q * (bind * scale);
    let d = Quat::from_xyzw(t.x, t.y, t.z, 0.0) * q;
    [q.into(), [d.x * 0.5, d.y * 0.5, d.z * 0.5, d.w * 0.5], [scale, 0.0, 0.0, 0.0]]
}

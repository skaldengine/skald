//! Knochen für die Grafikkarte. Eine Figur samt allem, was sie sich über Orte gemerkt hat, an eine andere Stelle der Welt setzen, ohne Ruck.
use super::Animator;
use glam::{Mat4, Quat, Vec3};

/// Knochen aus [`Animator::skin`] verschieben
pub fn shift_bone(b: &mut [[f32; 4]; 3], by: Vec3) {
    // Duale Quaternion: der zweite Teil ist die halbe Verschiebung mal Drehung
    let d = Quat::from_xyzw(by.x, by.y, by.z, 0.0) * Quat::from_array(b[0]);
    b[1].iter_mut().zip(d.to_array()).for_each(|(a, d)| *a += d * 0.5);
}

/// Knochen für die Karte: Drehung, Verschiebung, Größe als duale Quaternion. `bind`: Ruhelage im Modell
#[inline]
pub(super) fn skin_bone(q: Quat, p: Vec3, bind: Vec3, scale: f32) -> [[f32; 4]; 3] {
    let t = p - q * (bind * scale);
    let d = Quat::from_xyzw(t.x, t.y, t.z, 0.0) * q;
    [q.into(), [d.x * 0.5, d.y * 0.5, d.z * 0.5, d.w * 0.5], [scale, 0.0, 0.0, 0.0]]
}

impl Animator {
    pub(super) fn write_skin(&mut self, scale: f32) {
        (0..self.rig.bind.len()).for_each(|b| self.skin_bone(b, scale));
    }
    #[inline]
    pub(super) fn skin_bone(&mut self, b: usize, scale: f32) {
        let (q, p) = self.global[b];
        self.skin[b] = skin_bone(q, p, self.rig.bind[b], scale);
    }
    pub fn shift(&mut self, by: Vec3) {
        self.line.at.iter_mut().for_each(|p| *p += by);
        self.feet.iter_mut().for_each(|f| f.shift(by));
        self.treads.shift(by);
        if let Some(m) = &mut self.motion {
            m.shift(by);
        }
        self.settle.shift(by);
        self.last_pos += by;
        self.beast.shift(by);
        for s in &mut self.sheets {
            s.at.1 += by;
            s.p.iter_mut().chain(&mut s.old).for_each(|p| *p += by);
        }
        self.drapes.iter_mut().for_each(|d| d.cloth.shift(by));
        self.global.iter_mut().for_each(|g| g.1 += by);
        self.skin.iter_mut().for_each(|b| shift_bone(b, by));
        self.weapon.iter_mut().for_each(|w| *w = Mat4::from_translation(by) * *w);
        self.falls.iter_mut().for_each(|f| f.pos += by);
    }
}

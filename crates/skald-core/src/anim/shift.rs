//! Eine Figur samt allem, was sie sich über Orte gemerkt hat, an eine andere Stelle der Welt setzen, ohne Ruck.
use super::Animator;
use glam::{Mat4, Quat, Vec3};

/// Knochen aus [`Animator::skin`] verschieben
pub fn shift_bone(b: &mut [[f32; 4]; 3], by: Vec3) {
    // Duale Quaternion: der zweite Teil ist die halbe Verschiebung mal Drehung
    let d = Quat::from_xyzw(by.x, by.y, by.z, 0.0) * Quat::from_array(b[0]);
    b[1].iter_mut().zip(d.to_array()).for_each(|(a, d)| *a += d * 0.5);
}

impl Animator {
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
        self.swing_on(by);
        self.global.iter_mut().chain(&mut self.past).for_each(|g| g.1 += by);
        self.stand.iter_mut().for_each(|s| s.pos += by);
        self.aim.iter_mut().for_each(|a| a.to += by);
        self.warp.iter_mut().for_each(|w| w.to += by);
        self.skin.iter_mut().for_each(|b| shift_bone(b, by));
        self.weapon.iter_mut().for_each(|w| *w = Mat4::from_translation(by) * *w);
        self.falls.iter_mut().for_each(|f| f.pos += by);
    }
}

//! Angehängtes: Waffen in der Hand, Dinge an Knochen. Folgt in jedem Bild seinem Träger.
use crate::{
    scene::quat_deg,
    world::{Attach, AttachTo, Char, HANGS, World},
};
use glam::{Mat3, Mat4, Quat, Vec3};

/// Griff und Klinge auf dem Rücken, von der Brust aus: schräg über die rechte Schulter
const BACK: (Vec3, Vec3) = (Vec3::new(0.17, 0.26, 0.185), Vec3::new(-0.52, -0.85, 0.03));

impl Char {
    /// Waffe auf dem Weg zwischen Hand und Rücken
    fn stowed(&self) -> Mat4 {
        let k = self.stow * self.stow * (3.0 - 2.0 * self.stow);
        let Some(b) = self.anim.rig.bone("chest") else { return self.anim.weapon[1] };
        let ((q, p), u) = (self.anim.global[b], self.anim.rig.unit());
        let (x, y) = (BACK.1.normalize(), Vec3::Z);
        let rot = q * Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
        let (_, hand, at) = self.anim.weapon[1].to_scale_rotation_translation();
        // Über die Schulter, nicht durch den Kopf
        let over = q * Vec3::new(0.30, 0.10, 0.0) * (k * (1.0 - k) * 4.0) * u;
        Mat4::from_rotation_translation(hand.slerp(rot, k), at.lerp(p + q * BACK.0 * u, k) + over)
    }
}

impl World {
    /// Gegenstand in die rechte Hand geben.
    pub fn wield(&mut self, who: u32, item: u32) {
        let Some(w) = self.get(who).and_then(|e| e.char.as_ref()).and_then(|c| c.desc.weapon.clone()) else { return };
        let local = Mat4::from_scale_rotation_translation(Vec3::splat(w.scale), quat_deg(w.rot), w.offset);
        if let Some(e) = self.get_mut(item) {
            e.attach = Some(Attach { parent: who, to: AttachTo::Hand(1), local });
        }
    }
    /// Angehängtes folgt seinem Träger.
    pub fn follow(&mut self) {
        let mut k = 0;
        while let Some(i) = self.entities.next(k, HANGS) {
            k = i + 1;
            let Some(a) = self.entities[i].attach.clone() else { continue };
            let Some(p) = self.get(a.parent) else { continue };
            let s = Mat4::from_scale(Vec3::splat(p.scale.x));
            let base = match (&p.char, a.to) {
                (Some(c), AttachTo::Hand(1)) if c.stow > 0.0 => c.stowed() * s,
                (Some(c), AttachTo::Hand(k)) => c.anim.weapon[k] * s,
                // Die Nummer kann aus einem alten Spielstand oder von einem anderen Rechner kommen
                (Some(c), AttachTo::Bone(b)) => match c.anim.global.get(b) {
                    Some((q, at)) => Mat4::from_rotation_translation(*q, *at) * s,
                    None => p.xform(),
                },
                _ => p.xform(),
            };
            let (sc, q, t) = (base * a.local).to_scale_rotation_translation();
            let e = &mut self.entities[i];
            (e.scale, e.rot, e.pos) = (sc, q, t);
            // Um den Griff schließen sich die Finger
            if let AttachTo::Hand(k) = a.to
                && let Some(c) = self.get_mut(a.parent).and_then(|p| p.char.as_mut())
                && (k == 0 || c.stow < 0.5)
            {
                let much = c.desc.weapon.as_ref().map_or(0.8, |w| w.fist);
                c.anim.side.fists.hold(k, much);
            }
        }
    }
}

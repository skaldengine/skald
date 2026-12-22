//! Angehängtes: Waffen in der Hand, Dinge an Knochen. Folgt in jedem Bild seinem Träger.
use crate::{
    scene::quat_deg,
    world::{Attach, AttachTo, World},
};
use glam::{Mat4, Vec3};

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
        for i in 0..self.entities.len() {
            let Some(a) = self.entities[i].attach.clone() else { continue };
            let Some(p) = self.get(a.parent) else { continue };
            let s = Mat4::from_scale(Vec3::splat(p.scale.x));
            let base = match (&p.char, a.to) {
                (Some(c), AttachTo::Hand(k)) => c.anim.weapon[k] * s,
                (Some(c), AttachTo::Bone(b)) => {
                    Mat4::from_rotation_translation(c.anim.global[b].0, c.anim.global[b].1) * s
                }
                _ => p.xform(),
            };
            let (sc, q, t) = (base * a.local).to_scale_rotation_translation();
            let e = &mut self.entities[i];
            (e.scale, e.rot, e.pos) = (sc, q, t);
        }
    }
}

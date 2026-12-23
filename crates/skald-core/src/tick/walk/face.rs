//! Gesicht nach der Haltung: Augen drehen, Mimik weiterrechnen. Weit weg von der Kamera ruht es.
use crate::{
    anim::FWD,
    face::See,
    world::{Char, World},
};
use glam::{Quat, Vec3};

/// Bis zu dieser Entfernung lebt ein Gesicht, Meter bei Größe 1
const NEAR: f32 = 40.0;

impl World {
    pub(super) fn animate_face(&mut self, i: usize, look: Option<Vec3>) {
        let (dt, eye) = (self.dt, self.eye_near(self.entities[i].pos));
        let e = &mut self.entities[i];
        let (pos, scale) = (e.pos, e.scale.x);
        let Char { face, anim, yaw, .. } = &mut **e.char.as_mut().unwrap();
        let Some(f) = face else { return };
        if f.talk.is_none() && eye.distance(pos) > NEAR * scale {
            return;
        }
        let Some(head) = anim.rig.bone("head").map(|b| anim.global[b]) else { return };
        // Ohne Augenknochen: wo Augen ungefähr sitzen
        let side = |k: usize| Vec3::new(if k == 0 { -0.032 } else { 0.032 }, 0.09, -0.08) * scale;
        let eyes = [0, 1].map(|k| f.bones[k].map_or_else(|| head.1 + head.0 * side(k), |b| anim.global[b].1));
        let body = Quat::from_rotation_y(yaw.to_radians());
        debug_assert!((body * FWD).is_finite());
        f.step(&See { dt, head, eyes, body, target: look });
        for (b, q) in f.bones.into_iter().zip(f.eyes) {
            if let Some(b) = b {
                anim.turn_bone(b, q, scale);
            }
        }
        // Wirkt auf die nächste Haltung
        (anim.nod, anim.share) = (f.head, f.kind.desc.eyes.head);
    }
}

//! Hände und Füße am Seil: Hand über Hand, die Füße klemmen es oder gehen an der Wand.
use super::{APART, Swing};
use crate::{
    anim::Grip,
    traverse::{
        ctx::{Ctx, Me, level},
        limb::{FOOT, Limbs},
        way::sole_grip,
    },
};
use glam::{Quat, Vec3};

impl Swing {
    pub(super) fn grip(&self, k: usize, anchor: Vec3) -> Grip {
        let a = self.at[k];
        let along = (anchor - self.hand).normalize_or(Vec3::Y);
        let p = if a <= self.s { self.hand + along * (self.s - a) } else { self.hand - self.up * (a - self.s) };
        let right = self.face.cross(Vec3::Y).normalize_or(Vec3::X);
        let out = if k == 0 { -right } else { right };
        // Die Faust schließt sich um das Seil, der Daumen zeigt hinauf
        let ahead = (self.face - along * self.face.dot(along)).normalize_or(self.face);
        Grip { at: p + ahead * 0.012 + out * 0.012, out, up: ahead, bend: 118.0, round: 0.018, w: 1.0 }
    }
    /// Hand über Hand, mit dem Seil mitgehend
    pub(super) fn hands(&mut self, limbs: &mut Limbs, anchor: Vec3, moved: Vec3, s: f32) {
        for k in [0, 1] {
            limbs.0[k].carry(moved);
            let free = limbs.0[k].goal().w < 0.5;
            let mid = self.s - APART * 0.5 * s;
            let off = self.at[k] - mid;
            let far = off.abs() > (APART * 0.5 + 0.12) * s;
            let other = (self.at[1 - k] - mid) * off.signum();
            if free || (far && other < off.abs() && limbs.may(k)) {
                if far {
                    self.at[k] = mid - off.signum() * (APART * 0.5 + 0.10) * s;
                }
                limbs.0[k].reach(self.grip(k, anchor), 0, if self.t < 0.3 { 0.09 } else { 0.15 }, 0.05 * s);
            } else {
                limbs.0[k].track(self.grip(k, anchor));
            }
        }
    }
    pub(super) fn feet(&mut self, me: &Me, limbs: &mut Limbs, body: Quat, moved: Vec3, cx: &Ctx) {
        let s = cx.s;
        let r = body * Vec3::X;
        // Zwischen Wand und Seil setzen die Füße neu an, statt hinüberzurutschen
        let new = std::mem::replace(&mut self.treads, self.wall.is_some()) != self.wall.is_some();
        if new {
            limbs.0[FOOT..].iter_mut().for_each(|l| l.free(0.12));
        }
        if let Some(n) = self.wall {
            let flat = level(n).normalize_or(-self.face);
            let hips = me.pos + Vec3::Y * 0.96 * s;
            for k in [0, 1] {
                let low = if k == 0 { 0.50 } else { 0.36 };
                let ahead = self.v * 0.12;
                let want = hips + r * if k == 0 { -0.14 } else { 0.14 } * s - Vec3::Y * low * s + ahead;
                let l = &limbs.0[FOOT + k];
                let off = (l.goal().at - want).reject_from(flat).length();
                if (l.goal().w < 0.5 || off > 0.20 * s) && limbs.may(FOOT + k) {
                    match cx.feel.ray(want, -flat, 0.75 * s) {
                        Some(h) => {
                            let sole = (h.normal + Vec3::Y * 0.25).normalize();
                            let toe = (Vec3::Y - h.normal * h.normal.y).normalize_or(Vec3::Y);
                            limbs.0[FOOT + k].reach(sole_grip(h.pos, sole, -toe), h.entity, 0.17, 0.09 * s);
                        }
                        None => limbs.0[FOOT + k].free(0.2),
                    }
                }
            }
            return;
        }
        let swing = self.swings && self.v.length() > 1.8 * s;
        for k in [0, 1] {
            let l = &mut limbs.0[FOOT + k];
            l.carry(moved);
            if swing {
                l.free(0.25);
                continue;
            }
            // Das Seil läuft zwischen den Füßen hindurch
            let side = if k == 0 { -0.045 } else { 0.045 };
            let at = self.hand - self.up * (self.long() + if k == 0 { 0.05 } else { 0.0 } * s) + r * side * s;
            let tip = (self.up + body * Vec3::NEG_Z * 0.8).normalize_or(self.up);
            let g = sole_grip(at, tip, -(body * Vec3::NEG_Z));
            if l.goal().w >= 0.5 {
                l.track(g)
            } else if !l.busy() {
                l.reach(g, 0, 0.25, 0.0)
            }
        }
    }
}

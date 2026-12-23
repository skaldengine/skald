//! Hände an feste Stellen führen: Griffe, Wände, Zügel, die zweite Hand an der Waffe.
use super::{
    super::{
        animator::{Animator, Frame},
        arms::held,
        math::{FWD, turn_to},
    },
    feet::bend,
    map::RigMap,
};
use glam::{Quat, Vec3};
use skald_asset::motion::Human as H;

/// Ziel einer Hand oder eines Fußes in der Welt
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    /// Mitte der Handfläche, beim Fuß der Ballen
    pub pos: Vec3,
    /// Drehung der Hand oder des Fußes, ohne: wie in der Haltung
    pub rot: Option<Quat>,
    /// 0..1
    pub w: f32,
}

/// Richtung vom Handgelenk zu den Knöcheln in Ruhe
fn knuckles(f: &Frame, k: usize) -> Vec3 {
    let l = &f.rig.arm[k];
    (f.rig.bind[l.c] - f.rig.bind[l.b]).normalize_or(Vec3::NEG_Y)
}
/// Mitte der Handfläche, vom Handgelenk aus
fn palm(f: &Frame, k: usize) -> Vec3 {
    let s = if k == 0 { 1.0 } else { -1.0 };
    (knuckles(f, k) * 0.085 + Vec3::new(s * 0.018, 0.0, 0.0)) * f.u
}

impl Animator {
    /// Eine Hand mit ihrem Arm auf ein Ziel legen
    pub(super) fn reach_hand(&mut self, f: &Frame, map: &RigMap, k: usize, r: &Reach) {
        let get = |i: usize| map.bone[i];
        let (Some(a), Some(b), Some(c)) = (get(H::ARM[k]), get(H::FORE[k]), get(H::HAND[k])) else { return };
        let w = r.w.clamp(0.0, 1.0);
        if w <= 0.0 {
            return;
        }
        let (q, p) = self.global[c];
        let rot = r.rot.map_or(q, |r| q.slerp(r, w));
        let to = p.lerp(r.pos - rot * palm(f, k), w);
        // Der Ellenbogen weicht nach unten und außen aus
        let s = if k == 0 { -1.0 } else { 1.0 };
        bend(&mut self.global, [a, b, c], to, f.ry * Vec3::new(s * 0.5, -0.8, 0.3), 0.985);
        self.global[c].0 = rot;
        if let Some(e) = map.bone[H::FINGERS[k]] {
            self.global[e] = (rot, self.global[c].1 + rot * f.off(e, c));
        }
    }
    /// Linke Hand an den Griff der Waffe in der rechten
    pub(super) fn grip_both(&mut self, f: &Frame, map: &RigMap, w: f32) {
        let l = &f.rig.arm;
        let (q, p) = self.global[l[1].c];
        let rod = q * FWD;
        let pos = p + q * palm(f, 1) - rod * f.i.second * f.u;
        let elbow = self.global[l[0].b].1;
        let rot = turn_to((rod, pos - elbow), (FWD, knuckles(f, 0)));
        self.reach_hand(f, map, 0, &Reach { pos, rot: Some(rot), w });
    }
    /// Linke Hand an den Vorderschaft: `at` in den Achsen der Faust, x entlang des Stabs, z zu den Knöcheln. Weit
    /// vorn umfasst sie den Schaft längs, nah am Griff legt sie sich um die rechte
    pub(super) fn grip_stock(&mut self, f: &Frame, map: &RigMap, at: Vec3, w: f32) {
        let l = &f.rig.arm;
        let (q, p) = self.global[l[1].c];
        let gun = held(q * FWD, q * knuckles(f, 1), p + q * palm(f, 1));
        let pos = gun.transform_point3(at * f.u);
        let elbow = self.global[l[0].b].1;
        let arm = (pos - elbow).normalize_or(f.ry * FWD);
        let (rod, along) = if at.length() > 0.12 {
            // Von unten: Die Finger greifen quer zum Lauf nach rechts, die Handfläche trägt
            (gun.transform_vector3(at).normalize(), gun.transform_vector3(Vec3::Y) + arm * 0.6)
        } else {
            (q * FWD, arm)
        };
        let rot = turn_to((rod, along), (FWD, knuckles(f, 0)));
        self.reach_hand(f, map, 0, &Reach { pos, rot: Some(rot), w });
    }
    /// Waffen liegen in den Händen, wie auch immer die dorthin gekommen sind
    pub(super) fn hold_weapons(&mut self, f: &Frame) {
        for k in 0..2 {
            let (q, p) = self.global[f.rig.arm[k].c];
            self.weapon[k] = held(q * FWD, q * knuckles(f, k), p + q * palm(f, k));
        }
    }
}
impl Animator {
    /// Ein Bein auf ein Ziel legen, etwa auf eine Sprosse
    pub(super) fn reach_foot(&mut self, f: &Frame, map: &RigMap, k: usize, r: &Reach) {
        let get = |i: usize| map.bone[i];
        let (Some(a), Some(b), Some(c)) = (get(H::LEG[k]), get(H::SHIN[k]), get(H::FOOT[k])) else { return };
        let w = r.w.clamp(0.0, 1.0);
        let (q, p) = self.global[c];
        let rot = r.rot.map_or(q, |r| q.slerp(r, w));
        let ball = map.bone[H::TOE[k]].map_or(Vec3::new(0.0, -0.055, -0.14) * f.u, |t| f.off(t, c));
        let ahead = self.global[a].0 * Vec3::NEG_Z;
        bend(&mut self.global, [a, b, c], p.lerp(r.pos - rot * ball, w), ahead, 0.985);
        self.global[c].0 = rot;
        if let Some(t) = map.bone[H::TOE[k]] {
            self.global[t] = (rot, self.global[c].1 + rot * ball);
        }
    }
}

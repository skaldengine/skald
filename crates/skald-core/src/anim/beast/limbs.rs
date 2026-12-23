//! Beine: vom Fuß aufwärts gerechnet. Der unterste Knochen (Mittelfuß, Röhrbein) klappt mit der Länge des Beins auf
//! und zu wie eine Feder, die beiden darüber erreichen dann seinen Anfang.
use super::{Beast, desc::Kind, plan::Plan, pose::BeastPose, trunk::Trunk};
use crate::{
    anim::{
        animator::Frame,
        math::{turn_to, two_bone},
    },
    scene::quat_deg,
};
use glam::{Quat, Vec3};
use std::f32::consts::PI;

/// Zehenspitze vor der Mitte der Sohle, um sie rollt der Fuß ab
pub(super) fn tip(p: &Plan, scale: f32) -> Vec3 {
    Vec3::new(0.0, 0.0, if p.kind == Kind::Horse { -0.05 } else { -0.075 }) * p.h * scale
}

impl Beast {
    /// Schulterblatt (oder der Knochen, an dem das Bein hängt) und Hüftgelenk von Bein `k`
    pub(super) fn hip(&self, k: usize, f: &Frame, p: &Plan, global: &[(Quat, Vec3)]) -> ((Quat, Vec3), Vec3) {
        let (l, x, s, bind) = (&p.legs[k], &self.feet[k], f.i.scale, &f.rig.bind);
        let (qh, ph) = global[l.hold];
        let mut hang = (qh, ph);
        if let Some(g) = l.girdle {
            // Das Schulterblatt gleitet mit dem Bein vor und zurück und tritt unter Last hervor
            let swing = (x.ahead * 24.0).clamp(-17.0, 17.0);
            let up = qh * Vec3::Y * ((x.load - 0.5) * 0.03 * p.h * s);
            hang = (qh * quat_deg([0.0, swing, 0.0]), ph + qh * ((bind[g] - bind[l.hold]) * s) + up);
        }
        let from = l.girdle.unwrap_or(l.hold);
        (hang, hang.1 + hang.0 * ((bind[l.bones[0]] - bind[from]) * s))
    }

    /// Schulterblatt, Bein und Fuß `k` stellen. Gibt zurück, wie weit der Fuß seine Stelle verfehlt, in Hüfthöhen
    pub(super) fn leg(
        &self,
        k: usize,
        f: &Frame,
        p: &Plan,
        t: &Trunk,
        pose: &BeastPose,
        global: &mut [(Quat, Vec3)],
    ) -> f32 {
        let (l, x, s, bind) = (&p.legs[k], &self.feet[k], f.i.scale, &f.rig.bind);
        let h = p.h * s;
        let front = p.place(l.home.z) > 0.0;
        let (blade, hip) = self.hip(k, f, p, global);
        if let Some(g) = l.girdle {
            global[g] = blade;
        }
        let (joint, rot) = self.sole(k, f, p, t, pose);

        let top = bind[l.bones[0]];
        let rest = bind[l.foot] - top;
        let side = (t.q * l.hinge).normalize();
        let axis = turn_to((joint - hip, side), (rest, l.hinge)) * l.hinge;
        let mut end = joint;
        if l.bones.len() == 3 {
            // Winkel des untersten Knochens gegen die Linie Fuß–Hüfte
            let (up0, m0) = (-rest.normalize(), (bind[l.bones[2]] - bind[l.foot]).normalize());
            let a0 = l.hinge.dot(up0.cross(m0)).atan2(up0.dot(m0));
            let ratio = joint.distance(hip) / (l.rest * s);
            let most = (l.reach / l.rest).max(1.02);
            let open = if ratio > 1.0 { ((most - ratio) / (most - 1.0)).max(0.0) } else { 1.0 + (1.0 - ratio) * 1.7 };
            let fold = (x.lift / (0.2 * h)).clamp(0.0, 1.0).max(x.loose * 0.6);
            let extra = match (front, p.kind) {
                (_, Kind::Insect) => 0.0,
                (true, Kind::Horse) => -78.0,
                (true, _) => -66.0,
                (false, _) => 26.0,
            } * fold;
            let a = (a0 * open.min(2.4)).clamp(-1.9, 1.9) + extra.to_radians();
            // Nie so weit abgeknickt, dass die beiden oberen ihn nicht mehr erreichen
            let (d, m, full) = (joint.distance(hip).max(1e-4), l.len[2] * s, (l.len[0] + l.len[1]) * s * 0.955);
            let most = ((d * d + m * m - full * full) / (2.0 * d * m)).clamp(-1.0, 1.0).acos();
            let a = a.clamp(-most, most);
            end = joint + Quat::from_axis_angle(axis, a) * (hip - joint).normalize_or(Vec3::Y) * (l.len[2] * s);
        }
        let (r1, r2) = (bind[l.bones[1]] - top, bind[*l.bones.get(2).unwrap_or(&l.foot)] - top);
        let out = r1 - r2 * (r1.dot(r2) / r2.length_squared());
        // Gestreckt gebaute Beine verraten nicht, wohin sie knicken: vorne nach hinten, hinten nach vorne
        let out = if out.length() < 0.02 * p.h { Vec3::Z * if front { 1.0 } else { -1.0 } } else { out };
        let pole = turn_to((end - hip, side), (r2, l.hinge)) * out;
        let (knee, low) = two_bone(hip, end, l.len[0] * s, l.len[1] * s, pole);
        global[l.bones[0]] = (turn_to((knee - hip, axis), (r1, l.hinge)), hip);
        global[l.bones[1]] = (turn_to((low - knee, axis), (r2 - r1, l.hinge)), knee);
        let mut last = low;
        if l.bones.len() == 3 {
            let d = (joint - low).normalize_or(Vec3::NEG_Y);
            let r = bind[l.foot] - bind[l.bones[2]];
            global[l.bones[2]] = (turn_to((d, axis), (r, l.hinge)), low);
            last = low + d * (l.len[2] * s);
        }
        global[l.foot] = (rot, last);
        last.distance(joint) / h
    }

    /// Fußgelenk und Drehung des Fußes über seiner Sohle
    pub(super) fn sole(&self, k: usize, f: &Frame, p: &Plan, t: &Trunk, pose: &BeastPose) -> (Vec3, Quat) {
        let (l, x, s) = (&p.legs[k], &self.feet[k], f.i.scale);
        let h = p.h * s;
        let off = pose.foot(p, k) * h;
        let grip = x.at.lerp(f.root(l.home * s).with_y(x.level), pose.exact) + f.ry * off;
        let body = t.mid + t.q * ((l.home - p.middle()) * s + off);
        let floor = (f.ground)(body.x, body.z).0;
        let at = grip.lerp(body.with_y(body.y.max(floor + 0.02 * h)), pose.loose);

        // Zehen hängen in der Luft nach, kurz vor dem Boden heben sie sich. Am Ende des Stands rollt er ab
        let hoof = p.kind == Kind::Horse;
        let pitch = match x.air {
            Some(a) => {
                let high = (x.lift / (0.12 * h)).clamp(0.0, 1.0).max(x.loose * 0.7);
                let hang = (a.q.powf(0.8) * PI).sin() * high * if hoof { 74.0 } else { 58.0 };
                9.0 * (a.q * 4.0 - 3.0).max(0.0) - hang
            }
            None if self.beat.goes && p.legs.len() <= 4 => {
                let q = self.beat.leg(k) / self.beat.duty;
                -((q - 0.72) / 0.28).clamp(0.0, 1.0).powi(2) * if hoof { 38.0 } else { 24.0 }
            }
            None => 0.0,
        };
        let pitch = pitch - pose.loose * 32.0 - (off.y / h * 160.0).clamp(0.0, 45.0) * (1.0 - pose.loose);
        let up = Vec3::Y.lerp(x.normal, if x.air.is_some() { 0.4 } else { 0.9 }).normalize_or(Vec3::Y);
        let flat = Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(x.yaw.to_radians());
        let flat = flat.slerp(t.q, pose.loose);
        let roll = Quat::from_rotation_x(pitch.to_radians());
        // Um die Zehenspitze kippen
        let tip = tip(p, s);
        let ankle = Vec3::Y * (self.ankle[k] * s);
        (at + flat * (tip + roll * (ankle - tip)), flat * roll)
    }
}

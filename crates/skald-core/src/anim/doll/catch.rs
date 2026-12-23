//! Einen Sturz abfangen: Die Hände gehen zum Boden, dorthin, wo der Körper aufschlagen wird, der Kopf vom Boden weg.
//! Hoch in der Luft rudern die Arme.
use super::{
    super::math::{FWD, turn_to},
    plan::{DollPlan, Part},
};
use glam::{Quat, Vec3};

/// So lange vor dem Aufkommen strecken sich die Arme, Sekunden
const EARLY: f32 = 0.5;
/// So gestreckt kommen sie an. Ganz gerade Arme federn nicht
const REACH: f32 = 0.88;

/// Was die Figur von ihrem Sturz weiß
pub struct Tumble<'a> {
    /// Lage aller Teile
    pub at: &'a [(Quat, Vec3)],
    /// Geschwindigkeit der Brust
    pub vel: Vec3,
    /// Höhe des Bodens an einer Stelle
    pub ground: &'a dyn Fn(f32, f32) -> f32,
    pub gravity: f32,
    pub scale: f32,
    pub time: f32,
}

impl DollPlan {
    /// Haltung zum Abfangen: Drehung je Teil zum Elternteil und wie sehr sie statt der Schutzhaltung gilt.
    /// Leer bei allem, was keine Arme hat.
    pub fn catch(&self, t: &Tumble) -> Vec<(usize, Quat, f32)> {
        let Some(arms) = &self.arms else { return vec![] };
        let chest = self.parts[arms[0][0]].parent.unwrap_or(0);
        let (cq, cp) = t.at[chest];
        // Wohin es geht: Fahrt und Neigung zusammen
        let up = cq * Vec3::Y;
        let way = Vec3::new(t.vel.x + up.x * 2.5, 0.0, t.vel.z + up.z * 2.5);
        let lean = (way.length() / 1.5).min(1.0);
        let way = way.normalize_or(cq * FWD);
        let mut out = vec![];
        for (k, arm) in arms.iter().enumerate() {
            let side = if k == 0 { -1.0 } else { 1.0 };
            let [upper, fore, hand] = arm.map(|i| &self.parts[i]);
            let along = |p: &Part, next: &Part| next.socket.on - p.socket.at;
            let (d0, d1) = (along(upper, fore), along(fore, hand));
            let (l0, l1) = (d0.length() * t.scale, d1.length() * t.scale);
            let from = cp + cq * (upper.socket.on * t.scale);
            let full = l0 + l1;
            // Seitlich vom Weg aufsetzen, jede Hand auf ihrer Seite der Brust
            let out_side = cq * Vec3::X * side;
            let flat = Vec3::new(out_side.x, 0.0, out_side.z);
            let spot = from + way * (0.42 * full * lean) + flat * (0.22 * full) + t.vel * Vec3::new(0.12, 0.0, 0.12);
            let goal = Vec3::new(spot.x, (t.ground)(spot.x, spot.z) + 0.03 * t.scale, spot.z);
            // Wann die Schulter so tief ist, dass die Hand aufkommt
            let high = from.y - goal.y - 0.75 * full;
            let fall = -t.vel.y;
            let soon = ((fall * fall + 2.0 * t.gravity * high.max(0.0)).sqrt() - fall) / t.gravity.max(0.1);
            let share = ((EARLY - soon) / (EARLY * 0.6)).clamp(0.0, 1.0);
            let share = share * share * (3.0 - 2.0 * share);
            let dir = (goal - from).normalize_or(Vec3::NEG_Y);
            // Oben noch rudern: Die Arme kreisen gegeneinander
            let turn = t.time * 8.0 + k as f32 * std::f32::consts::PI;
            let row = out_side * 0.75 + (cq * FWD * turn.sin() + up * turn.cos()) * 0.55;
            let dir = row.normalize().lerp(dir, share).normalize_or(dir);
            let len = (goal - from).length().clamp(full * 0.45, full * REACH);
            let len = full * 0.85 + (len - full * 0.85) * share;
            let to = from + dir * len;
            // Der Ellbogen weicht nach außen und hinten aus
            let pole = (out_side * 0.8 - cq * FWD * 0.6 + up * 0.1).reject_from_normalized(dir).normalize_or(up);
            let x = ((l0 * l0 - l1 * l1 + len * len) / (2.0 * len)).clamp(-l0, l0);
            let elbow = from + dir * x + pole * (l0 * l0 - x * x).max(0.0).sqrt();
            let (a, b) = ((elbow - from).normalize_or(dir), (to - elbow).normalize_or(dir));
            // Die Achse des Ellbogens legt fest, wie weit sich der Oberarm verdreht
            let hinge = a.cross(b).normalize_or(dir.cross(pole));
            let rest = |d: Vec3| d1.cross(FWD).reject_from(d).normalize_or(Vec3::X);
            let q0 = turn_to((a, hinge), (d0, rest(d0)));
            let q1 = turn_to((b, hinge), (d1, rest(d1)));
            // Handfläche auf den Boden, die Finger zeigen vom Körper weg
            let palm = Quat::from_rotation_arc((q1 * d1).normalize(), (way + b * 0.5).normalize_or(b));
            let palm = Quat::IDENTITY.slerp(palm, share * 0.8);
            out.push((arm[0], cq.inverse() * q0, 1.0));
            out.push((arm[1], q0.inverse() * q1, 1.0));
            out.push((arm[2], q1.inverse() * palm * q1, 1.0));
        }
        // Kopf vom Boden weg: nach vorne in den Nacken, nach hinten auf die Brust
        if let Some(head) = self.parts.iter().position(|p| p.bone == self.head) {
            let nod = -way.dot(cq * FWD) * lean;
            let bend = if nod > 0.0 { nod * 38.0 } else { nod * 30.0 };
            out.push((head, Quat::from_rotation_x(-bend.to_radians()), 1.0));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{RagdollDesc, Rig};
    use skald_asset::{Bone, motion::Skeleton};
    use std::collections::BTreeMap;

    /// Hände in der Welt, wenn alle Gelenke der Haltung folgen
    fn hands(tilt: Quat, vel: Vec3, height: f32) -> (Vec<Vec3>, Vec3) {
        let s = Skeleton::human();
        let bone =
            |i: usize| Bone { name: s.names[i].clone(), parent: s.parent[i], pos: s.offset[i], rot: Quat::IDENTITY };
        let bones: Vec<_> = (0..s.len()).map(bone).collect();
        let rig = Rig::new(&bones).unwrap();
        let plan = DollPlan::new(&rig, &RagdollDesc::default(), &BTreeMap::new()).unwrap();
        let lift = Vec3::Y * height;
        let at: Vec<_> = plan.parts.iter().map(|p| (tilt, tilt * rig.bind[p.bone] + lift)).collect();
        let t = Tumble { at: &at, vel, ground: &|_, _| 0.0, gravity: 9.81, scale: 1.0, time: 0.0 };
        let c = plan.catch(&t);
        let arms = plan.arms.unwrap();
        let chest = plan.parts[arms[0][0]].parent.unwrap();
        let hands = arms.iter().map(|arm| {
            let (mut q, mut p) = at[chest];
            for i in arm {
                p += q * plan.parts[*i].socket.on;
                q *= c.iter().find(|c| c.0 == *i).unwrap().1;
            }
            p
        });
        (hands.collect(), at[chest].1)
    }
    #[test]
    fn hands_go_where_the_body_will_land() {
        for way in [Vec3::NEG_Z, Vec3::Z, Vec3::X] {
            // 45° gekippt, die Hüfte schon unten: Jetzt muss eine Hand am Boden sein. Fällt sie zur Seite, liegt die
            // andere Schulter dafür zu hoch
            let tilt = Quat::from_axis_angle(Vec3::Y.cross(way), 0.8);
            let (h, chest) = hands(tilt, way * 1.5 - Vec3::Y * 1.5, -0.5);
            assert!(h[0].y.min(h[1].y) < 0.2, "{way}: hands at {h:?}, chest at {chest}");
            for p in h {
                assert!(p.y < chest.y - 0.1 && p.y > -0.05, "{way}: hand at {p}, chest at {chest}");
                assert!((p - chest).dot(way) > -0.05, "{way}: hand at {p}, chest at {chest}");
            }
        }
    }
    #[test]
    fn high_up_the_arms_are_out() {
        let (h, chest) = hands(Quat::IDENTITY, Vec3::ZERO, 12.0);
        assert!(h[0].x < chest.x - 0.3 && h[1].x > chest.x + 0.3, "{h:?}");
    }
}

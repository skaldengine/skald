//! Einen Sturz abfangen: Die Hände gehen zum Boden, dorthin, wo der Körper aufschlagen wird, der Kopf vom Boden weg.
//! Hoch in der Luft rudern die Arme. Fällt sie zur Seite, stützt der untere Arm, der obere greift vor die Brust, und Rumpf
//! und Kopf neigen sich zur anderen Seite. Fällt sie nach hinten, rundet sich der Rücken, und die fast gestreckten Arme
//! gehen zur Seite: Ein Ellenbogen unter der Schulter wäre eine Säule, auf die sie prallt. Unten legt sie erst den Rumpf
//! und dann den Kopf ab, solange die Muskeln noch halten: Sonst fiele der Kopf aus der Höhe, in der sie ihn gehalten
//! haben, wenn ihre Kraft nachlässt.
use super::{
    super::math::{FWD, mix, smooth, turn_to},
    plan::{DollPlan, Part},
};
use glam::{Quat, Vec3};

/// So lange vor dem Aufkommen strecken sich die Arme, Sekunden
const EARLY: f32 = 0.5;
/// So gestreckt kommen sie an. Ganz gerade Arme federn nicht
const REACH: f32 = 0.88;
/// Nach hinten schon: Dort liegen sie schräg, und die Schulter gibt nach
const SPREAD: f32 = 0.97;
/// So viel runder werden Bauch und Brust im Sturz nach hinten, Grad
const CURL: f32 = 5.0;
/// So weit neigen sich Bauch, Brust und Kopf im Sturz zur Seite vom Boden weg, Grad
const ASIDE: [f32; 3] = [3.0, 3.0, 26.0];
/// So weit senkt sich der Kopf dann zum Boden, wenn sie auf der Seite liegt, Grad
const LAID: f32 = 20.0;

/// So weit nach vorne zeigt der obere Arm im Sturz zur Seite mindestens, als Teil seiner Länge: vor dem Bauch vorbei
const PAST: f32 = 0.7;

/// So weit ist der Kopf in der Schutzhaltung auf die Brust gezogen, Grad
pub(super) const NOD: f32 = 22.0;

/// Richtung `d` so nah wie möglich an `mid`, dass ein Gelenk mit `most` Bogenmaß Spiel hinkommt
fn within(d: Vec3, mid: Vec3, most: f32) -> Vec3 {
    if d.angle_between(mid) <= most {
        return d;
    }
    Quat::from_axis_angle(mid.cross(d).normalize_or(mid.any_orthonormal_vector()), most) * mid
}

/// Weicher Übergang von 0 auf 1, ab `from` in `over` Sekunden
fn ramp(t: f32, from: f32, over: f32) -> f32 {
    smooth(((t - from) / over).clamp(0.0, 1.0))
}

/// Was ein Teil beim Abfangen tut
pub struct Brace {
    pub part: usize,
    /// Drehung zum Elternteil
    pub to: Quat,
    /// Wie sehr sie statt der Schutzhaltung gilt
    pub share: f32,
    /// So viel der Kraft vom Anfang ist noch da, 1..0
    pub firm: f32,
    /// Vielfaches dieser Kraft
    pub effort: f32,
}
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
    /// Sekunden, seit sie unten ist
    pub low: f32,
}
impl Tumble<'_> {
    /// So lange nach dem Aufkommen führen die Muskeln sie noch, Sekunden
    pub const LAST: f32 = 2.0;
    /// So viel ihrer Kraft hat sie `low` Sekunden nach dem Aufkommen noch, 1..0
    pub fn calm(low: f32) -> f32 {
        (-(low - 0.25).max(0.0) * 1.9).exp()
    }
}

impl DollPlan {
    /// Haltung zum Abfangen und zum Ablegen. Leer bei allem, was keine Arme hat.
    pub fn catch(&self, t: &Tumble) -> Vec<Brace> {
        let Some(arms) = &self.arms else { return vec![] };
        let chest = self.parts[arms[0][0]].parent.unwrap_or(0);
        let (cq, cp) = t.at[chest];
        // Wohin es geht: Fahrt und Neigung zusammen
        let up = cq * Vec3::Y;
        let way = Vec3::new(t.vel.x + up.x * 2.5, 0.0, t.vel.z + up.z * 2.5);
        let lean = (way.length() / 1.5).min(1.0);
        let way = way.normalize_or(cq * FWD);
        // Wo der Boden von der Brust aus ist, bald und jetzt: x zur Seite, -z nach vorne, höchstens 1
        let down = cq.inverse() * (way * lean - Vec3::Y);
        let (side_on, ahead) = (down.x.clamp(-1.0, 1.0), -down.z.clamp(-1.0, 1.0));
        // So sehr fällt sie auf den Rücken
        let back = smooth((-ahead).max(0.0));
        let front = cq * FWD;
        let front = Vec3::new(front.x, 0.0, front.z);
        let mut out = vec![];
        let calm = Tumble::calm(t.low);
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
            // Zwischen der oberen Schulter und dem Boden liegt die eigene Brust: Dieser Arm muss vor ihr vorbei
            let (near, far) = ((side_on * side).max(0.0), (-side_on * side).max(0.0));
            let spot = from
                + way * ((0.42 - 0.27 * far) * full * lean)
                + flat * (0.22 * full * (1.0 - far))
                + front * (full * (0.2 * near + 0.5 * far))
                + t.vel * Vec3::new(0.12, 0.0, 0.12);
            // Auf den Rücken: neben ihr und eher zur Hüfte hin, weiter nach hinten reicht keine Schulter. Je tiefer sie
            // kommt, desto weiter zur Seite, sodass der Arm lang bleibt
            let tall = from.y - (t.ground)(from.x, from.z);
            let wide = ((SPREAD * full).powi(2) - tall * tall).max(0.0).sqrt().max(0.6 * full);
            let spot = spot.lerp(from - way * (0.2 * full * lean) + flat.normalize_or(out_side) * wide, back);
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
            // Der kürzeste Weg der oberen Hand führt durch den eigenen Leib: Der Arm stieße ihn mit aller Kraft hoch.
            // Nur sie muss vorne vorbei: Im Sturz nach hinten liegt der Boden hinter der Brust
            let own = cq.inverse() * dir;
            let dir = cq * own.with_z(own.z.min(mix(1.0, -PAST, far))).normalize_or(own);
            // Wohin die Schulter nicht kommt, dorthin darf der Muskel nicht ziehen: Er dreht sonst den Rumpf
            let (mid, limit) = (cq * upper.socket.parent * Vec3::X, &upper.socket.limit);
            let most = (limit[1][1].min(limit[2][1]) - 0.08).max(0.2);
            let dir = within(dir, mid, most);
            let len = (goal - from).length().clamp(full * 0.45, full * mix(REACH, SPREAD, back));
            let len = full * 0.85 + (len - full * 0.85) * share;
            let to = from + dir * len;
            // Der Ellbogen weicht nach außen und hinten aus, nur nicht zum Boden, und der obere nicht in den Bauch
            let pole =
                (out_side * (0.8 * (1.0 - near)) - cq * FWD * (0.6 - 1.2 * far) + up * 0.1).lerp(-(cq * FWD), back);
            let pole = pole.reject_from_normalized(dir).normalize_or(up);
            let x = ((l0 * l0 - l1 * l1 + len * len) / (2.0 * len)).clamp(-l0, l0);
            let a = dir * x + pole * (l0 * l0 - x * x).max(0.0).sqrt();
            let a = within(a.normalize_or(dir), mid, most);
            let b = (to - from - a * l0).normalize_or(dir);
            // Die Achse des Ellbogens legt fest, wie weit sich der Oberarm verdreht
            let hinge = a.cross(b).normalize_or(dir.cross(pole));
            let rest = |d: Vec3| d1.cross(FWD).reject_from(d).normalize_or(Vec3::X);
            let q0 = turn_to((a, hinge), (d0, rest(d0)));
            let q1 = turn_to((b, hinge), (d1, rest(d1)));
            // Handfläche auf den Boden, die Finger zeigen vom Körper weg
            let palm = Quat::from_rotation_arc((q1 * d1).normalize(), (way + b * 0.5).normalize_or(b));
            let palm = Quat::IDENTITY.slerp(palm, share * 0.8);
            let turns = [cq.inverse() * q0, q0.inverse() * q1, q1.inverse() * palm * q1];
            // Die Arme fangen das Gewicht und spannen sich mehr an als alles andere. Nach hinten geben sie eher nach, und
            // der obere trägt erst einmal nichts
            let effort = 1.0 + (0.7 - 0.3 * back) * calm * (1.0 - far);
            let hold = |(part, to)| Brace { part, to, share: calm, firm: calm, effort };
            out.extend(arm.iter().copied().zip(turns).map(hold));
        }
        // Kopf vom Boden weg: nach vorne in den Nacken, nach hinten auf die Brust, zur Seite auf die andere Schulter.
        // Ohne Richtung bleibt er in der Schutzhaltung
        let tilt = |by: f32| Quat::from_rotation_z((side_on * by).to_radians());
        let flat = 1.0 - ramp(t.low, 0.2, 0.5);
        for (k, i) in [self.parts[chest].parent, Some(chest)].into_iter().enumerate() {
            let Some(i) = i.filter(|i| self.parts[*i].parent.is_some()) else { continue };
            let round = Quat::from_rotation_x(-(CURL * back * flat).to_radians());
            let to = tilt(ASIDE[k] * flat) * round * self.parts[i].socket.brace;
            // Auf den Rücken rollt sie nur mit festem Rumpf ab. Ein lockerer knickt ein, und der Kopf fällt allein
            out.push(Brace { part: i, to, share: 1.0, firm: calm, effort: 1.0 + 0.7 * back * calm });
        }
        if let Some(head) = self.parts.iter().position(|p| p.bone == self.head) {
            let laid = ramp(t.low, 0.45, 0.75);
            let goal = if ahead > 0.0 { -30.0 } else { 38.0 };
            let bend = NOD + (goal * (1.0 - laid) - NOD) * ahead.abs();
            let to = tilt(mix(ASIDE[2], -LAID, laid)) * Quat::from_rotation_x(-bend.to_radians());
            // Der Hals hält, bis der Kopf liegt
            out.push(Brace { part: head, to, share: 1.0, firm: Tumble::calm(t.low - 0.8), effort: 1.0 });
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

    /// Schulter, Ellenbogen und Hand je Arm und die Brust in der Welt, wenn alle Gelenke der Haltung folgen, und wohin
    /// der Scheitel in der Brust zeigt
    fn joints(tilt: Quat, vel: Vec3, height: f32, low: f32) -> ([[Vec3; 3]; 2], Vec3, Vec3) {
        let s = Skeleton::human();
        let bone =
            |i: usize| Bone { name: s.names[i].clone(), parent: s.parent[i], pos: s.offset[i], rot: Quat::IDENTITY };
        let bones: Vec<_> = (0..s.len()).map(bone).collect();
        let rig = Rig::new(&bones).unwrap();
        let plan = DollPlan::new(&rig, &RagdollDesc::default(), &BTreeMap::new()).unwrap();
        let lift = Vec3::Y * height;
        let at: Vec<_> = plan.parts.iter().map(|p| (tilt, tilt * rig.bind[p.bone] + lift)).collect();
        let t = Tumble { at: &at, vel, ground: &|_, _| 0.0, gravity: 9.81, scale: 1.0, time: 0.0, low };
        let c = plan.catch(&t);
        let arms = plan.arms.unwrap();
        let chest = plan.parts[arms[0][0]].parent.unwrap();
        let all = arms.map(|arm| {
            let (mut q, mut p) = at[chest];
            arm.map(|i| {
                p += q * plan.parts[i].socket.on;
                q *= c.iter().find(|c| c.part == i).unwrap().to;
                p
            })
        });
        let head = plan.parts.iter().position(|p| p.bone == plan.head).unwrap();
        (all, at[chest].1, c.iter().find(|c| c.part == head).unwrap().to * Vec3::Y)
    }
    fn fall(tilt: Quat, vel: Vec3, height: f32, low: f32) -> ([Vec3; 2], Vec3, Vec3) {
        let (all, chest, head) = joints(tilt, vel, height, low);
        (all.map(|a| a[2]), chest, head)
    }
    #[test]
    fn on_the_back_the_hands_land_beside_it_and_no_elbow_before_them() {
        for (lean, height) in [(0.8, -0.5), (1.1, -0.25), (1.35, -0.06), (1.5, 0.06)] {
            let tilt = Quat::from_rotation_x(lean);
            for (k, [shoulder, elbow, hand]) in
                joints(tilt, Vec3::new(0.0, -1.5, 1.5), height, 0.0).0.iter().enumerate()
            {
                let aside = (hand.x - shoulder.x) * if k == 0 { -1.0 } else { 1.0 };
                assert!(hand.y.abs() < 0.12 && aside > 0.25, "{lean}: the hand is at {hand}");
                assert!(elbow.y > hand.y - 0.03, "{lean}: the elbow at {elbow} hits before the hand at {hand}");
            }
        }
    }
    #[test]
    fn hands_go_where_the_body_will_land() {
        for way in [Vec3::NEG_Z, Vec3::Z, Vec3::X] {
            // 45° gekippt, die Hüfte schon unten: Jetzt muss eine Hand am Boden sein. Fällt sie zur Seite, liegt die
            // andere Schulter dafür zu hoch
            let tilt = Quat::from_axis_angle(Vec3::Y.cross(way), 0.8);
            let (h, chest, _) = fall(tilt, way * 1.5 - Vec3::Y * 1.5, -0.5, 0.0);
            assert!(h[0].y.min(h[1].y) < 0.2, "{way}: hands at {h:?}, chest at {chest}");
            // Zur Seite ist der linke Arm der obere: Er ist vor der Brust, nicht in ihr
            let upper = way == Vec3::X;
            assert!(!upper || h[0].z < chest.z - 0.2, "{way}: the upper hand at {} is in the chest", h[0]);
            for (k, p) in h.into_iter().enumerate() {
                let under = if upper && k == 0 { 0.02 } else { 0.1 };
                assert!(p.y < chest.y - under && p.y > -0.05, "{way}: hand at {p}, chest at {chest}");
                assert!((p - chest).dot(way) > -0.05, "{way}: hand at {p}, chest at {chest}");
            }
        }
    }
    #[test]
    fn the_upper_arm_goes_around_the_belly_not_through_it() {
        for (lean, height) in [(0.3, -0.05), (0.6, -0.2), (0.8, -0.5), (1.1, -0.5)] {
            let tilt = Quat::from_axis_angle(Vec3::NEG_Z, lean);
            let ([[shoulder, elbow, hand], _], chest, _) = joints(tilt, Vec3::new(1.5, -1.5, 0.0), height, 0.0);
            // Mitte des Rumpfs von der Hüfte bis zum Hals. Bauch und Arm sind zusammen gut 15 cm dick
            let (low, long) = (chest - tilt * Vec3::Y * 0.3, tilt * Vec3::Y * 0.5);
            let off = |p: Vec3| p.distance(low + long * ((p - low).dot(long) / long.length_squared()).clamp(0.0, 1.0));
            let arm = (0..=8).map(|k| k as f32 / 8.0);
            let near = arm.flat_map(|t| [(shoulder + elbow) * 0.5 + (elbow - shoulder) * 0.5 * t, elbow.lerp(hand, t)]);
            let near = near.map(off).fold(f32::MAX, f32::min);
            assert!(near > 0.17, "{lean}: the arm is {near} m from the middle of the trunk");
        }
    }
    #[test]
    fn the_head_goes_away_from_the_ground() {
        for way in [Vec3::NEG_Z, Vec3::Z, Vec3::X, Vec3::NEG_X] {
            for lean in [0.3, 0.8, 1.4] {
                let tilt = Quat::from_axis_angle(Vec3::Y.cross(way), lean);
                let (_, _, head) = fall(tilt, way * 1.5 - Vec3::Y, -0.4, 0.0);
                assert!(head.dot(way) < -0.3, "{way}, {lean}: the head points to {head}");
            }
        }
    }
    #[test]
    fn on_the_ground_the_head_is_laid_down_before_the_neck_gives_in() {
        for way in [Vec3::X, Vec3::NEG_X] {
            let tilt = Quat::from_axis_angle(Vec3::Y.cross(way), 1.5);
            let at = |low: f32| fall(tilt, Vec3::ZERO, -0.8, low).2.dot(way);
            let steps: Vec<f32> = (0..=20).map(|k| at(k as f32 * 0.1)).collect();
            assert!(steps[0] < -0.3 && steps[20] > 0.2, "{way}: {steps:?}");
            assert!(steps.windows(2).all(|s| s[1] - s[0] < 0.2), "{way}: the head drops, {steps:?}");
        }
        assert!(Tumble::calm(1.25 - 0.8) > 0.6, "the neck holds while the head goes down");
    }
    #[test]
    fn high_up_the_arms_are_out() {
        let (h, chest, _) = fall(Quat::IDENTITY, Vec3::ZERO, 12.0, 0.0);
        assert!(h[0].x < chest.x - 0.3 && h[1].x > chest.x + 0.3, "{h:?}");
    }
}

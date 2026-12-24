//! Eine Aufnahme als Haltung aus Zielen lesen: wo Hände und Füße sind, wohin Knie und Ellenbogen zeigen. So hält auch wer
//! nach einer Aufnahme klettert, genau die Griffe, die es an dieser Wand gibt, und nicht die aus dem Studio.
use super::super::{
    math::{FWD, wrap},
    pose::Pose,
    side::angle,
};
use glam::{Quat, Vec3};
use skald_asset::motion::{BonePose, Human as H, Skeleton};

/// Winkel eines Pfeils in der Ebene quer zur Blickrichtung, Grad
fn clock(v: Vec3) -> f32 {
    v.y.atan2(v.x).to_degrees()
}
/// Wohin ein Gelenk aus der Geraden zwischen seinen Enden heraustritt. `None`: gestreckt
fn bulge(a: Vec3, mid: Vec3, b: Vec3) -> Option<Vec3> {
    let d = (b - a).normalize_or(Vec3::NEG_Y);
    let v = mid - a;
    Some(v - d * v.dot(d)).filter(|v| v.length() > 0.04)
}
/// Die Hüfte bleibt dabei, wo sie in Ruhe ist: Ihren Ort bestimmt, wer die Figur trägt
pub(in super::super) fn reached(s: &Skeleton, p: &BonePose) -> Pose {
    let mut out = Pose::default();
    if s.len() != H::COUNT || p.rot.len() != H::COUNT {
        return out;
    }
    let mut all: Vec<(Quat, Vec3)> = vec![];
    s.places(p, &mut all);
    let at = |i: usize| all[i].1 - p.root + Vec3::Y * H::HIP;
    let (chest, rest) = (all[H::CHEST].0, s.rest());
    (out.hips_r, out.spine, out.chest) = (p.rot[H::HIPS], p.rot[H::SPINE], p.rot[H::CHEST]);
    out.head = p.rot[H::NECK] * p.rot[H::HEAD];
    // Beide zählen von der Mitte zwischen den Schultern aus, die nur der Brust folgt
    let mid = (rest[H::ARM[0]] + rest[H::ARM[1]]) * 0.5 - rest[H::CHEST];
    let mid = at(H::CHEST) + chest * mid;
    for (k, side) in [(0, -1.0), (1, 1.0)] {
        let (hand, foot) = (H::HAND[k], H::FOOT[k]);
        out.hand[k] = at(hand) - mid;
        out.blade[k] = all[hand].0 * FWD;
        out.grip[k] = 0.35 + (angle(p.rot[H::FINGERS[k]], FWD) * side / 1.2).max(-0.3);
        if let Some(v) = bulge(at(H::ARM[k]), at(H::FORE[k]), at(hand)).filter(|v| v.truncate().length() > 0.02) {
            let own = Vec3::new(side * 0.45, -0.75, 0.0);
            out.elbow[k] = (wrap(clock(v) - clock(own)) * side).clamp(-120.0, 120.0);
        }
        out.foot[k] = at(foot) - Vec3::Y * rest[foot].y;
        let ahead = all[foot].0 * FWD;
        out.foot_yaw[k] = (-ahead.x).atan2(-ahead.z).to_degrees();
        if let Some(v) = bulge(at(H::LEG[k]), at(H::SHIN[k]), at(foot)).filter(|v| v.with_y(0.0).length() > 0.02) {
            out.knee[k] = (-(-v.x).atan2(-v.z).to_degrees() * side).clamp(-80.0, 80.0);
        }
    }
    out.exact = 1.0;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_recorded_pose_becomes_its_goals() {
        let s = Skeleton::human();
        let mut p = BonePose::rest(&s);
        let still = reached(&s, &p);
        assert!((still.foot[0].y).abs() < 1e-4 && still.hips == Vec3::ZERO && still.hand[1].y < -0.4);
        // Die Hüfte steht zwei Meter höher, der rechte Arm greift nach oben, das linke Knie ist vorn
        p.root.y += 2.0;
        p.rot[H::ARM[1]] = Quat::from_rotation_x(170f32.to_radians());
        p.rot[H::LEG[0]] = Quat::from_rotation_x(80f32.to_radians());
        p.rot[H::SHIN[0]] = Quat::from_rotation_x(-80f32.to_radians());
        let r = reached(&s, &p);
        assert!(r.hand[1].y > 0.4 && (r.hand[0] - still.hand[0]).length() < 1e-4, "{}", r.hand[1]);
        assert!(r.foot[0].y > 0.25 && r.foot[0].z < -0.3 && r.knee[0].abs() < 20.0, "{} {}", r.foot[0], r.knee[0]);
        assert!((r.foot[1] - still.foot[1]).length() < 1e-4, "the height of the hips is left out");
    }
}

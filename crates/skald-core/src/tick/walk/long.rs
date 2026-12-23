//! Lange Leiber: Ein Tier ist für andere eine liegende Kapsel und stößt auch mit Brust und Kruppe an Wände.
use crate::{
    phys::{Build, Footing, Phys, seg_seg},
    world::{Char, Entity},
};
use glam::{Quat, Vec3};

/// Ab der Mitte so weit nach vorne und hinten reicht der Leib, `None` bei allen, die ein Kreis gut genug umschreibt
pub(super) fn reach(e: &Entity, c: &Char) -> Option<Vec3> {
    let p = c.anim.rig.beast.as_ref()?;
    let half = (p.long - c.desc.radius).max(0.0) * e.scale.x;
    (half > 0.2 * c.desc.radius * e.scale.x).then(|| Quat::from_rotation_y(c.yaw.to_radians()) * Vec3::NEG_Z * half)
}
/// Vom nächsten Punkt des einen Leibs zum nächsten des anderen, waagrecht
pub(super) fn between(a: Vec3, half_a: Option<Vec3>, b: Vec3, half_b: Option<Vec3>) -> Vec3 {
    let (a, b) = (a.with_y(0.0), b.with_y(0.0));
    if half_a.is_none() && half_b.is_none() {
        return b - a;
    }
    let (ha, hb) = (half_a.unwrap_or_default(), half_b.unwrap_or_default());
    let on_b = seg_seg(a - ha, a + ha, b - hb, b + hb).1;
    let on_a = seg_seg(on_b, on_b, a - ha, a + ha).1;
    on_b - on_a
}
/// Brust und Kruppe aus Wänden herausschieben. Gibt den Weg zurück, höchstens so weit, dass es nicht ruckt
pub(super) fn ends(phys: &Phys, foot: &Footing, b: &Build, at: Vec3, half: Vec3, dt: f32) -> Vec3 {
    let mut out = Vec3::ZERO;
    for end in [half, -half] {
        let p = at + end;
        let y = foot.top(p.x, p.z, at.y + b.foot + half.length() * 0.6, b.foot * 2.0 + half.length() * 1.2).y;
        let y = if (y - at.y).abs() < b.foot + half.length() * 0.9 { y } else { at.y };
        out += phys.free(b, p.with_y(y)).with_y(0.0);
    }
    out.clamp_length_max(3.0 * dt)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_bodies_meet_at_their_sides() {
        let long = Some(Vec3::Z * 1.0);
        // Neben der Kruppe: der Abstand zählt quer, nicht zur Mitte
        let d = between(Vec3::ZERO, long, Vec3::new(1.0, 5.0, 0.8), None);
        assert!(d.distance(Vec3::X) < 1e-4, "{d}");
        let d = between(Vec3::ZERO, long, Vec3::new(0.0, 0.0, 3.0), long);
        assert!(d.distance(Vec3::Z) < 1e-4, "{d}");
    }
}

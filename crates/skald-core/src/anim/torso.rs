//! Hüfte, Rücken, Brust, Hals und Kopf: Trägheit, federnde Treffer, Hang und Blick.
use super::{
    animator::{Animator, Frame},
    legs::Foot,
    math::{damp, swing_out},
    pose::Pose,
    settle::{CHEST, HIPS, SPINE},
};
use crate::scene::quat_deg;
use glam::{Quat, Vec3};

impl Animator {
    /// Ein Treffer federt aus. Wie weit er sie gerade biegt, in Figurachsen
    pub(super) fn shake_off(&mut self, f: &Frame) -> Vec3 {
        swing_out(&mut self.hurt, &mut self.hurt_v, 13.8, 0.62, f.dt);
        f.ry.inverse() * self.hurt
    }
    /// Beschleunigung neigt den Körper, Bremsen richtet ihn auf. Treffer federn aus.
    pub(super) fn spring(&mut self, f: &Frame, pose: &mut Pose) {
        let dt = f.dt;
        let acc = (f.i.vel - self.last_vel) / dt.max(1e-3);
        self.last_vel = f.i.vel;
        self.lean = self.lean.lerp((f.ry.inverse() * acc / f.u).clamp_length_max(22.0), damp(7.0, dt));
        pose.hips_r = quat_deg([0.0, self.lean.z * 0.55, -self.lean.x * 0.55]) * pose.hips_r;
        let h = self.shake_off(f);
        pose.spine = quat_deg([h.x * 40.0, h.z * 60.0, -h.x * 50.0]) * pose.spine;
        pose.head = quat_deg([0.0, h.z * -50.0, h.x * 30.0]) * pose.head;
    }

    pub(super) fn solve_torso(&mut self, f: &Frame, pose: &Pose, feet: &[Foot; 2]) {
        let [hi, si, ci, ni, he] = f.rig.spine;
        let rh = f.ry * pose.hips_r;
        let hips = f.root(Vec3::new(0.0, f.rig.bind[hi].y * f.i.scale, 0.0) + pose.hips * f.u);
        let low = if f.probe.is_some() { reach(f, rh, hips, feet) } else { sink(f, pose) };
        let hips = hips + Vec3::Y * self.ease_sink(f, low);
        let (rh, hips) = self.settle.ease(HIPS, (rh, hips), 0.0);
        self.global[hi] = (rh, hips);
        let rs = self.settle.turn(SPINE, rh * pose.spine);
        self.global[si] = (rs, hips + rh * f.off(si, hi));
        let rc = self.settle.turn(CHEST, rs * pose.chest);
        self.global[ci] = (rc, self.global[si].1 + rs * f.off(ci, si));
        self.turn_look(f, rc);
        let nod = Quat::IDENTITY.slerp(self.nod, 0.5);
        let lk = quat_deg([self.look.x * 0.5, self.look.y * 0.5, 0.0]);
        // Kopf hält sich gegen Oberkörperdrehung gerade
        let level = if f.i.look.is_none() { (rc.inverse() * f.ry).slerp(Quat::IDENTITY, 0.45) } else { Quat::IDENTITY };
        self.global[ni] = (
            rc * level.slerp(Quat::IDENTITY, 0.5) * lk * pose.head.slerp(Quat::IDENTITY, 0.5) * nod,
            self.global[ci].1 + rc * f.off(ni, ci),
        );
        self.global[he] =
            (rc * level * lk * lk * pose.head * self.nod, self.global[ni].1 + self.global[ni].0 * f.off(he, ni));
    }
    /// Blick: Kopf dreht mit Grenzen, Hals übernimmt die Hälfte
    pub(super) fn turn_look(&mut self, f: &Frame, rc: Quat) {
        let [_, _, ci, _, he] = f.rig.spine;
        let want = f.i.look.map_or(Vec3::ZERO, |t| {
            let eye = self.global[ci].1 + rc * f.off(he, ci);
            let d = rc.inverse() * (t - eye);
            Vec3::new(
                (-d.x).atan2(-d.z).to_degrees().clamp(-52.0, 52.0),
                d.y.atan2(Vec3::new(d.x, 0.0, d.z).length()).to_degrees().clamp(-35.0, 34.0),
                0.0,
            ) * if d.z > 0.4 * d.length() { 0.0 } else { 1.0 }
        });
        self.look = self.look.lerp(want * self.share, damp(7.0, f.dt));
    }
}
/// Auf Stufen und Steinen: Hüfte sinkt nur so weit, wie ein Bein sonst zu kurz wäre
pub(super) fn reach(f: &Frame, rh: Quat, hips: Vec3, feet: &[Foot; 2]) -> f32 {
    if f.i.airborne {
        return 0.0;
    }
    // Wie viel das Bein fehlt: hier, und auf ebenem Boden, wo es so gewollt ist
    let (mut here, mut flat) = (0.0f32, 0.0f32);
    for (l, foot) in f.rig.leg.iter().zip(feet) {
        let hip = hips + rh * f.off(l.a, f.rig.spine[0]);
        let d = foot.ankle - hip;
        let long = (l.la + l.lb) * f.i.scale * 0.985;
        let need = d.y + (long * long - d.x * d.x - d.z * d.z).max(long * long * 0.1).sqrt();
        here = here.min(need);
        flat = flat.min(need - (foot.level - f.i.pos.y));
    }
    (here - flat).clamp(-0.5 * f.u, 0.0)
}
/// Hüfte sinkt so weit, dass der tiefere Fuß den Boden erreicht
fn sink(f: &Frame, pose: &Pose) -> f32 {
    if f.i.airborne {
        return 0.0;
    }
    let [l, r] = pose.foot.map(|p| {
        let at = f.root(p * f.u);
        (f.ground)(at.x, at.z).0
    });
    (l.min(r) - f.i.pos.y).clamp(-0.45 * f.u, 0.0)
}

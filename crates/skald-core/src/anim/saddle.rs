//! Reiten: Becken und Füße gehören dem Sattel, Oberkörper und Arme machen weiter, was die Animation will. Der Reiter
//! federt den Tritt des Tiers ab, trabt leicht und beugt sich im Galopp vor. Auf- und Absteigen ist derselbe Weg.
use super::{
    animator::{Animator, Frame},
    layers::Blend,
    math::{damp, mix, smooth, spring},
    pose::Pose,
    shift::skin_bone,
};
use crate::scene::quat_deg;
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

/// Was die Welt über den Sitz weiß
#[derive(Clone, Copy, Debug)]
pub struct Ride {
    /// Sitzfläche in der Welt
    pub q: Quat,
    pub at: Vec3,
    /// Steigbügel: seitlicher Abstand und Tiefe, Meter in der Welt
    pub stirrup: [f32; 2],
    /// 0 = steht daneben, 1 = sitzt
    pub k: f32,
    /// −1 = steigt links auf, 1 = rechts
    pub side: f32,
    /// Wo er vorher stand oder nachher steht: vom Reitersitz aus in Figurachsen, dazu die Drehung in Grad
    pub stand: (Vec3, f32),
    /// Trab, Galopp 0..1 und die Stelle im Takt
    pub trot: f32,
    pub gallop: f32,
    pub phase: f32,
}
/// Nachfedern: Höhe über dem Sattel und ihr Tempo, dazu geglättet Trab und Galopp
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Bounce {
    y: f32,
    v: f32,
    ready: bool,
    trot: f32,
    gallop: f32,
}

/// Weg zwischen zwei Werten einer Liste (k, Wert)
fn along(list: &[(f32, Vec3)], k: f32) -> Vec3 {
    let i = list.iter().rposition(|l| l.0 <= k).unwrap_or(0);
    let (a, b) = (list[i], list[(i + 1).min(list.len() - 1)]);
    a.1.lerp(b.1, smooth(((k - a.0) / (b.0 - a.0).max(1e-4)).clamp(0.0, 1.0)))
}

impl Animator {
    /// Haltung im Sattel über die der Animation legen. Der Standort der Figur ist dabei die Höhe der Steigbügel.
    pub(super) fn sit(&mut self, f: &Frame, r: &Ride, mix_: &mut Blend) {
        let u = f.u;
        let (low, act) = (r.stirrup[1], mix_.act);
        // Alles vom Sitz aus in Figurachsen
        let tilt = f.ry.inverse() * r.q;
        let sat = smooth(((r.k - 0.7) / 0.3).clamp(0.0, 1.0));
        let b = &mut self.bounce;
        if !b.ready || f.dt <= 0.0 || (b.y - r.at.y).abs() > 0.4 * u {
            *b = Bounce { y: r.at.y, v: 0.0, ready: true, ..*b };
        }
        b.trot += (r.trot - b.trot) * damp(4.0, f.dt);
        b.gallop += (r.gallop - b.gallop) * damp(3.0, f.dt);
        let (trot, gallop) = (b.trot, b.gallop);
        let mut off = b.y - r.at.y;
        spring(&mut off, &mut b.v, 15.0, f.dt);
        // In den Sattel hinein geht es nicht, darüber nur ein Stück
        off = off.clamp(-0.012 * u, 0.10 * u);
        b.y = r.at.y + off;
        // Leichttraben: jeden zweiten Schlag aus dem Sattel. Im Galopp steht er in den Bügeln.
        let beat = r.phase * TAU;
        let post = 0.085 * (0.5 - 0.5 * beat.cos()) * trot + 0.075 * gallop;
        let rock = (beat + 0.6).sin() * (2.0 + 3.0 * gallop) * (gallop.max(trot * 0.4));
        let rise = Vec3::new(0.0, 0.105 + post, -0.05 * gallop) * sat;
        let sit = (tilt * (rise * u) + Vec3::Y * off * sat) / u;
        let fold = 9.0 + 7.0 * trot + 22.0 * gallop;
        let t = tilt.slerp(Quat::IDENTITY, 0.45);
        let mut p = Pose {
            hips: sit,
            hips_r: t * quat_deg([0.0, -fold * 0.5 + rock, 0.0]),
            spine: quat_deg([0.0, -fold * 0.3 - rock * 0.5, 0.0]),
            chest: quat_deg([0.0, -fold * 0.2 - rock * 0.3, 0.0]),
            head: quat_deg([0.0, fold * 0.75, 0.0]),
            // Zügel: Hände tief vor dem Bauch, sie gehen mit dem Hals mit
            hand: [-1.0, 1.0].map(|s| Vec3::new(0.09 * s, -0.40 + 0.04 * gallop, -0.33 - 0.09 * gallop)),
            blade: [Vec3::new(0.75, 0.55, -0.3).normalize(), Vec3::new(-0.75, 0.55, -0.3).normalize()],
            elbow: [14.0; 2],
            grip: [0.95; 2],
            foot: [-1.0, 1.0].map(|s| tilt * Vec3::new(r.stirrup[0] * s, -low, -0.04 * u) / u),
            foot_yaw: [9.0, -9.0],
            knee: [26.0; 2],
            exact: 1.0,
            ..Pose::default()
        };
        if r.k < 1.0 {
            self.climb(r, &mut p, u);
        }
        // Stehende Haltung der Animation, dorthin verschoben, wo er neben dem Tier steht
        let stand = {
            let (at, yaw) = (r.stand.0 / u, Quat::from_rotation_y(r.stand.1.to_radians()));
            let mut s = mix_.pose;
            let hip = Vec3::Y * (f.rig.bind[f.rig.spine[0]].y * f.i.scale / u);
            s.hips = at + yaw * (s.hips + hip);
            s.hips_r = yaw * s.hips_r;
            s.hand = s.hand.map(|h| yaw * h);
            s.blade = s.blade.map(|h| yaw * h);
            s.foot = s.foot.map(|x| at + yaw * x);
            s.foot_yaw = s.foot_yaw.map(|y| y + r.stand.1);
            s.exact = 1.0;
            s
        };
        let w = smooth((r.k / 0.18).clamp(0.0, 1.0));
        let up = 1.0 - act * sat;
        let mut out = stand.lerp2(&p, w, w * up);
        if act * sat > 0.0 {
            // Eine Animation führt den Oberkörper: er beugt sich trotzdem mit
            out.spine *= quat_deg([0.0, -fold * 0.25 * act * sat, 0.0]);
        }
        // Von der Sitzfläche zurück auf den Standort unter den Bügeln und auf die Hüfthöhe in Ruhe
        let floor = low / u;
        out.hips.y += floor - f.rig.bind[f.rig.spine[0]].y * f.i.scale / u;
        out.foot.iter_mut().for_each(|x| x.y += floor);
        (mix_.pose, mix_.full) = (out, 1.0);
    }
    /// Die Enden der Zügel liegen in den Händen des Reiters (`palms`), `w`: wie fest er sie schon hält
    pub fn take_reins(&mut self, palms: [Vec3; 2], w: f32, scale: f32) {
        let rig = self.rig.clone();
        for (b, at) in rig.beast.iter().filter_map(|p| p.reins).flatten().zip(palms) {
            let (q, p) = self.global[b];
            self.global[b] = (q, p.lerp(at, w));
            self.skin[b] = skin_bone(q, self.global[b].1, rig.bind[b], scale);
        }
    }
    /// Aufsteigen: linker Fuß in den Bügel, hochdrücken, das andere Bein über die Kruppe
    fn climb(&self, r: &Ride, p: &mut Pose, u: f32) {
        let (s, k) = (r.side, r.k);
        let at = r.stand.0 / u;
        let (near, far) = if s < 0.0 { (0, 1) } else { (1, 0) };
        let (wide, low) = (r.stirrup[0] / u, r.stirrup[1] / u);
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let hip = [
            (0.0, v(at.x, at.y + 0.93, at.z)),
            (0.2, v(at.x * 0.9, at.y + 0.86, at.z * 0.6)),
            (0.48, v(s * (wide + 0.02), 0.12, 0.05)),
            (0.72, v(s * 0.16, 0.32, 0.02)),
            (1.0, p.hips),
        ];
        let over = [
            (0.0, v(at.x + s * 0.12, at.y, at.z + 0.12)),
            (0.26, v(at.x + s * 0.12, at.y, at.z + 0.12)),
            (0.5, v(s * (wide + 0.16), -0.30, 0.34)),
            (0.68, v(s * 0.02, 0.30, 0.66)),
            (0.84, v(-s * (wide + 0.12), -0.16, 0.40)),
            (1.0, p.foot[far]),
        ];
        let first = [
            (0.0, v(at.x - s * 0.1, at.y, at.z - 0.08)),
            (0.11, v(at.x - s * 0.05, (at.y - low) * 0.5 + 0.12, at.z - 0.12)),
            (0.24, p.foot[near]),
            (1.0, p.foot[near]),
        ];
        p.hips = along(&hip, k);
        p.foot[far] = along(&over, k);
        p.foot[near] = along(&first, k);
        // Er dreht sich zum Tier hin und beugt sich beim Übersteigen über den Sattel
        let (face, lean) = (bump(k, 0.0, 0.62) * 46.0 * s, bump(k, 0.25, 0.98) * 34.0);
        p.hips_r = quat_deg([face, -lean, -s * 9.0 * bump(k, 0.2, 0.8)]) * p.hips_r;
        p.head = quat_deg([0.0, lean * 0.5, 0.0]) * p.head;
        p.foot_yaw[far] = mix(p.foot_yaw[far], face * 0.6, bump(k, 0.0, 0.5));
        // Beide Hände halten sich vorne am Sattel fest
        let hold = bump(k, 0.02, 0.95);
        let want = [-1.0, 1.0].map(|x| v(0.13 * x - s * 0.10, -0.22, -0.40));
        p.hand = [0, 1].map(|i| p.hand[i].lerp(want[i], hold));
        p.knee[far] = mix(p.knee[far], 55.0, bump(k, 0.4, 0.95));
    }
}
/// 0 an beiden Enden, 1 in der Mitte
fn bump(k: f32, a: f32, b: f32) -> f32 {
    let x = ((k - a) / (b - a)).clamp(0.0, 1.0);
    smooth((x * 3.0).min((1.0 - x) * 3.0).min(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_way_into_the_saddle_has_no_jumps() {
        let list = [(0.0, Vec3::ZERO), (0.4, Vec3::Y), (1.0, Vec3::X)];
        assert_eq!((along(&list, 0.0), along(&list, 0.4), along(&list, 1.0)), (Vec3::ZERO, Vec3::Y, Vec3::X));
        let far = (0..200).map(|k| along(&list, k as f32 / 200.0).distance(along(&list, (k + 1) as f32 / 200.0)));
        assert!(far.fold(0.0, f32::max) < 0.03);
    }
}

//! Reiten: Becken und Füße gehören dem Sattel, Oberkörper und Arme machen weiter, was die Animation will. Der Reiter
//! federt den Tritt des Tiers ab, trabt leicht und beugt sich im Galopp vor. Auf- und Absteigen ist derselbe Weg.
use super::{
    animator::{Animator, Frame},
    beast::Tact,
    bounce::{Bounce, Reins},
    hold::Hold,
    layers::Blend,
    math::{mix, smooth, spring},
    pose::Pose,
    skin::skin_bone,
    wheel::Rim,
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
    /// Was das Tier unter ihm tut
    pub tact: Tact,
    pub reins: Reins,
    /// Ein Stuhl statt eines Sattels: Füße so weit nach vorn, Hände am Lenkrad oder an der Waffe
    pub chair: Option<(f32, Option<Vec3>)>,
    /// Das Lenkrad vor ihm, wenn er dort die Hände haben soll
    pub wheel: Option<Rim>,
    /// Auf diesem Platz gibt es nichts zu lenken: Die Hände liegen auf den Schenkeln
    pub lap: bool,
}

/// Weg zwischen zwei Werten einer Liste (k, Wert)
fn along(list: &[(f32, Vec3)], k: f32) -> Vec3 {
    let i = list.iter().rposition(|l| l.0 <= k).unwrap_or(0);
    let (a, b) = (list[i], list[(i + 1).min(list.len() - 1)]);
    a.1.lerp(b.1, smooth(((k - a.0) / (b.0 - a.0).max(1e-4)).clamp(0.0, 1.0)))
}

impl Animator {
    /// Hände am Lenkrad, sobald er sitzt. Eine Waffe im Anschlag oder eine Aktion braucht sie selbst
    pub(super) fn steer(&mut self, u: f32, dt: f32) -> Option<Hold> {
        let r = self.saddle?;
        let free = self.layers.is_empty() && r.chair.is_some_and(|c| c.1.is_none());
        let w = if free { smooth(((r.k - 0.75) / 0.25).clamp(0.0, 1.0)) } else { 0.0 };
        self.bounce.hands.steer(&r.wheel?, w, u, dt)
    }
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
        b.feel(&r.tact, f.i.vel.with_y(0.0).length(), f.dt);
        let (trot, gallop) = (b.trot, b.gallop);
        let (up, arc, leap, swim, fly) = (b.leap * (r.tact.rise * 0.4).clamp(0.0, 1.0), b.arc, b.leap, b.swim, b.fly);
        let mut off = b.y - r.at.y;
        spring(&mut off, &mut b.v, 15.0, f.dt);
        // In den Sattel hinein geht es nicht, darüber nur ein Stück
        off = off.clamp(-0.012 * u, 0.10 * u);
        b.y = r.at.y + off;
        // Leichttraben: jeden zweiten Schlag aus dem Sattel. Im Galopp steht er in den Bügeln.
        let beat = r.tact.phase * TAU;
        // Über einem Hindernis geht er mit und gibt die Zügel nach
        let post = 0.085 * (0.5 - 0.5 * beat.cos()) * trot + 0.075 * gallop + 0.10 * up;
        let rock = (beat + 0.6).sin() * (2.0 + 3.0 * gallop) * (gallop.max(trot * 0.4));
        let rise = Vec3::new(0.0, 0.105 + post, -0.05 * gallop) * sat;
        let sit = (tilt * (rise * u) + Vec3::Y * off * sat) / u;
        // Auf einem Stuhl lehnt er sich an und kippt mit ihm
        let chair = r.chair.is_some();
        let fold = if chair { -13.0 } else { b.fold(r.tact.rise) };
        // Im Flug liegt er mit in der Kurve, am Boden bleibt er aufrechter als das Tier
        let t = if chair { tilt } else { tilt.slerp(Quat::IDENTITY, mix(0.45, 0.12, fly)) };
        // In den Bogen hinein sitzen und blicken
        let (inside, gaze) = if chair { (0.0, 0.0) } else { (arc * 0.9, arc * 2.2) };
        let mut p = Pose {
            hips: sit,
            hips_r: t * quat_deg([0.0, -fold * 0.5 + rock, inside]),
            spine: quat_deg([gaze * 0.2, -fold * 0.3 - rock * 0.5, 0.0]),
            chest: quat_deg([gaze * 0.3, -fold * 0.2 - rock * 0.3, 0.0]),
            head: quat_deg([gaze * 0.5, fold * 0.75, 0.0]),
            // Zügel: Hände tief vor dem Bauch, sie gehen mit dem Hals mit. Im Bogen nimmt die innere an
            hand: [-1.0, 1.0].map(|s| {
                let give = 0.09 * gallop + 0.13 * leap + 0.05 * swim + (s * arc * 0.012).clamp(-0.08, 0.08);
                Vec3::new(0.09 * s, -0.40 + 0.04 * gallop + 0.05 * leap + 0.06 * swim, -0.33 - give)
            }),
            blade: [Vec3::new(0.75, 0.55, -0.3).normalize(), Vec3::new(-0.75, 0.55, -0.3).normalize()],
            elbow: [14.0; 2],
            grip: [0.95; 2],
            // Schwimmt das Tier, zieht er die Beine nach hinten hoch
            foot: [-1.0, 1.0]
                .map(|s| tilt * Vec3::new(r.stirrup[0] * s, -low * (1.0 - 0.16 * swim), (-0.04 + 0.16 * swim) * u) / u),
            foot_yaw: [9.0, -9.0],
            knee: [26.0; 2],
            exact: 1.0,
            ..Pose::default()
        };
        if let Some((reach, aim)) = r.chair {
            at_the_wheel(&mut p, tilt, [r.stirrup[0], low, reach].map(|x| x / u));
            if r.lap {
                p.hand = [-1.0, 1.0].map(|s| tilt * Vec3::new(0.14 * s, -0.43, -0.27));
                p.blade = [-1.0, 1.0].map(|s| tilt * Vec3::new(-0.8 * s, 0.1, -0.5).normalize());
                p.grip = [0.3; 2];
            }
            if let Some(a) = aim {
                p.grip = [0.95; 2];
                shoulder(&mut p, f.ry.inverse() * a);
            }
        }
        match r.chair {
            _ if r.k >= 1.0 => {}
            Some(_) => step_in(r, &mut p, u),
            None => self.climb(r, &mut p, u),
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
            if r.reins == Reins::Left && !chair {
                // Die linke Hand lenkt weiter
                (out.hand[0], out.blade[0], out.elbow[0]) = (p.hand[0], p.blade[0], p.elbow[0]);
                (out.grip[0], out.two) = (p.grip[0], 0.0);
            }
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
/// Füße nach vorn, Hände ans Lenkrad. `legs`: seitlich, unten, vorn
fn at_the_wheel(p: &mut Pose, tilt: Quat, [wide, low, reach]: [f32; 3]) {
    p.foot = [-1.0, 1.0].map(|s| tilt * Vec3::new(wide * s, -low, -reach));
    (p.foot_yaw, p.knee) = ([6.0, -6.0], [10.0; 2]);
    p.hand = [-1.0, 1.0].map(|s| tilt * Vec3::new(0.17 * s, -0.17, -0.40));
    p.blade = [-1.0, 1.0].map(|s| tilt * Vec3::new(-0.35 * s, 0.9, 0.25).normalize());
}
/// Waffe im Anschlag nach `a`, in Figurachsen. Was der Rumpf nicht schafft, machen Kopf und Arme
fn shoulder(p: &mut Pose, a: Vec3) {
    let side = a.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = side.cross(a);
    p.hand = [a * 0.56 - up * 0.07 - side * 0.02, a * 0.32 - up * 0.10 + side * 0.13];
    p.blade = [up; 2];
    let turn = (-a.x).atan2(-a.z).to_degrees().clamp(-110.0, 110.0);
    let lift = a.y.clamp(-1.0, 1.0).asin().to_degrees();
    p.spine = quat_deg([turn * 0.22, 0.0, 0.0]) * p.spine;
    p.chest = quat_deg([turn * 0.28, lift * 0.25, 0.0]) * p.chest;
    p.head = quat_deg([turn * 0.35, lift * 0.5, 0.0]) * p.head;
}
/// In ein Fahrzeug: das nahe Bein über die Schwelle, hinsetzen, das andere nachziehen
fn step_in(r: &Ride, p: &mut Pose, u: f32) {
    let (s, k, at) = (r.side, r.k, r.stand.0 / u);
    let near = if s < 0.0 { 0 } else { 1 };
    let far = 1 - near;
    // Von links steigt zuerst das rechte Bein ein
    let sill = |x: &Vec3| Vec3::new(at.x * 0.45, x.y + 0.22, x.z * 0.7);
    let (first, second) = (p.foot[far], p.foot[near]);
    let hip = [
        (0.0, at + Vec3::Y * 0.93),
        (0.3, Vec3::new(at.x * 0.8, (at.y + 0.86).max(0.16), at.z * 0.5)),
        (0.62, Vec3::new(at.x * 0.25, 0.14, 0.0)),
        (1.0, p.hips),
    ];
    let stand = |x: f32| at + Vec3::X * x;
    let one = if far == 0 { -0.11 } else { 0.11 };
    p.foot[far] = along(&[(0.0, stand(one)), (0.12, stand(one)), (0.32, sill(&first)), (0.52, first)], k);
    p.foot[near] = along(&[(0.0, stand(-one)), (0.55, stand(-one)), (0.76, sill(&second)), (0.96, second)], k);
    p.hips = along(&hip, k);
    let lean = bump(k, 0.15, 0.95) * 30.0;
    p.hips_r = quat_deg([0.0, -lean, 0.0]) * p.hips_r;
    p.head = quat_deg([0.0, lean * 0.5, 0.0]) * p.head;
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

//! Arme: Schlüsselbein, Ellenbogen und Hand folgen dem Ziel der Pose, die zweite Hand greift mit an die Waffe.
use super::{
    animator::{Animator, Frame},
    math::{FWD, OrElse, damp, mix, slerp_dir, turn_to, two_bone},
    pose::Pose,
    rock::follow,
    settle::{HAND, WRIST},
    side::{Fists, Grasp, angle},
};
use glam::{Mat4, Quat, Vec3};

/// Handgelenk und Richtung der Waffe
type Grip = (Vec3, Vec3);

impl Animator {
    pub(super) fn solve_arms(&mut self, f: &Frame, pose: &Pose) {
        let right = self.solve_arm(f, pose, 1, None);
        self.solve_arm(f, pose, 0, Some(right));
    }
    /// `lead`: Griff der rechten Hand, hinter dem die linke zufassen kann
    fn solve_arm(&mut self, f: &Frame, pose: &Pose, k: usize, lead: Option<Grip>) -> Grip {
        let l = &f.rig.arm[k];
        let s = if k == 0 { -1.0 } else { 1.0 };
        let (target, blade) = self.hand_goal(f, pose, k, lead);
        let d1 = f.rig.bind[l.c] - f.rig.bind[l.b];
        let grip = f.i.hold.map(|h| h.hand[k]).filter(|g| g.w > 0.0).map(|g| (g, g.wrist(d1, s, f.u)));
        let target = grip.map_or(target, |(g, (_, at))| target.lerp(at, g.w));
        let firm = grip.map_or(0.0, |(g, _)| g.w);
        let target = self.settle.ease(HAND + k, (Quat::IDENTITY, target), firm).1;
        let target = self.clear_hand(f, k, target, firm);
        let sh = self.raise_shoulder(f, k, target);
        let e = (pose.elbow[k] * s).to_radians();
        let mut pole = f.ry * Quat::from_axis_angle(FWD, -e) * Vec3::new(s * 0.45, -0.75, 0.55);
        if let Some((g, _)) = grip {
            // Ellenbogen nach unten, außen und weg von der Wand
            // In einer Spalte ist hinter ihr auch Fels
            let off = if f.i.hold.is_some_and(|h| h.walks) { 0.0 } else { 0.5 };
            let bent = f.ry * Vec3::new(s * 0.55, -0.7, 0.0) + g.out * off;
            pole = pole.lerp(bent, g.w);
        }
        let long = (l.la * f.i.scale, l.lb * f.i.scale);
        let (el, wr) = two_bone(sh, target, long.0, long.1, pole);
        let clear = f.i.hold.and_then(|h| h.rock[k]).and_then(|r| r.bend(sh, el, wr, f.ry * Vec3::X * s, 0.065 * f.u));
        let pole =
            f.ry * follow(&mut self.bent[k], f.ry.inverse() * (wr - sh), f.ry.inverse() * clear.unwrap_or(pole), f.dt);
        let el =
            if f.i.hold.is_some() || self.settle.busy() { two_bone(sh, target, long.0, long.1, pole).0 } else { el };
        let d0 = f.rig.bind[l.b] - f.rig.bind[l.a];
        // Gelenkachse in Ruhe: Unterarm klappt nach vorne
        let hinge0 = d0.cross(FWD).normalize();
        let hinge = (el - sh).cross(wr - el).normalize_or_else(|| (el - sh).cross(-pole).normalize());
        let upper = turn_to((el - sh, hinge), (d0, hinge0));
        let fore = turn_to((wr - el, hinge), (d1, hinge0));
        // Hand: Stab liegt quer in der Faust, Fingerknöchel in Verlängerung des Unterarms
        let knuckles = (wr - el).normalize_or(Vec3::NEG_Y);
        let rod = Quat::from_axis_angle(knuckles, pose.roll[k].to_radians()) * blade;
        let mut hand = turn_to((rod, knuckles), (FWD, d1));
        if let Some((g, (q, _))) = grip {
            hand = hand.slerp(q, g.w);
        }
        let hand = self.settle.ease(WRIST + k, (hand, Vec3::ZERO), firm).0;
        self.global[l.a] = (upper, sh);
        self.global[l.b] = (twist(fore, hand, d1.normalize()), el);
        self.global[l.c] = (hand, wr);
        let bend = (pose.grip[k] - 0.35) * 1.2;
        let bend = grip.map_or(bend, |(g, _)| mix(bend, g.bend.to_radians(), g.w));
        self.side.fists.pose[k] = Fists::from_bend(bend);
        if let Some((g, _)) = grip.filter(|(g, _)| g.round > 0.0 && g.w > 0.5) {
            self.side.fists.hold(k, Grasp::Round(g.round / f.i.scale.max(1e-3)));
        }
        if let Some(fi) = l.end {
            let curl = Quat::from_axis_angle(FWD, s * bend);
            self.global[fi] = (hand * curl, wr + hand * f.off(fi, l.c));
        }
        // Griffmitte liegt in der Handfläche
        let palm = wr + hand * (d1.normalize() * 0.085 * f.u + Vec3::new(-s * 0.018 * f.u, 0.0, 0.0));
        self.weapon[k] = held(rod, knuckles, palm);
        (wr, blade)
    }
    /// Eine Hand ohne Halt gerät nicht in den Fels, an dem die Figur gerade ist. Über niedrige Mauern schwingt sie frei
    fn clear_hand(&mut self, f: &Frame, k: usize, target: Vec3, firm: f32) -> Vec3 {
        let rock = f.i.hold.and_then(|h| h.rock[k]).filter(|r| r.deep >= 2.0);
        let out = rock.map_or(Vec3::ZERO, |r| r.before(target, 0.06 * f.u) - target);
        // Schneller als ein Fuß: Beim Hinausziehen kommt die Wand mit 3 m/s näher
        self.push[k] = self.push[k].lerp(out, damp(45.0, f.dt));
        target + self.push[k] * (1.0 - firm)
    }
    /// Wohin die Hand will und wohin die Waffe zeigt
    fn hand_goal(&self, f: &Frame, pose: &Pose, k: usize, lead: Option<Grip>) -> Grip {
        let rig = f.rig;
        let ci = rig.spine[2];
        let (rc, chest) = self.global[ci];
        let mid_bind = (rig.bind[rig.arm[0].a] + rig.bind[rig.arm[1].a]) * 0.5;
        let mid = chest + rc * ((mid_bind - rig.bind[ci]) * f.i.scale);
        let t = mid + f.ry * (pose.hand[k] * f.u);
        let blade = f.ry * pose.blade[k];
        match lead {
            // Zweite Hand sitzt hinter der ersten am Griff
            Some((hand, rod)) if pose.two > 0.0 => {
                (t.lerp(hand - rod * f.i.second * f.u, pose.two), slerp_dir(blade, rod, pose.two))
            }
            _ => (t, blade),
        }
    }
    /// Schlüsselbein folgt der Hand ein Stück. Gibt den Ort der Schulter zurück.
    fn raise_shoulder(&mut self, f: &Frame, k: usize, target: Vec3) -> Vec3 {
        let (cl, ci, arm) = (f.rig.clav[k], f.rig.spine[2], f.rig.arm[k].a);
        let rc = self.global[ci].0;
        let base = self.global[ci].1 + rc * f.off(cl, ci);
        let rest = rc * f.off(arm, cl);
        let reach = (target - base).normalize_or(Vec3::Y);
        let q = Quat::from_rotation_arc(
            rest.normalize(),
            rest.normalize().lerp(reach, 0.16 + 0.14 * reach.y.max(0.0)).normalize(),
        ) * rc;
        self.global[cl] = (q, base);
        base + q * f.off(arm, cl)
    }
}
/// Unterarm dreht sich zur Hälfte mit der Hand mit
fn twist(fore: Quat, hand: Quat, axis: Vec3) -> Quat {
    fore * Quat::from_axis_angle(axis, angle(fore.inverse() * hand, axis) * 0.5)
}
/// Lage der Waffe: x entlang des Stabs, z zu den Knöcheln
pub(super) fn held(rod: Vec3, knuckles: Vec3, palm: Vec3) -> Mat4 {
    let x = rod.normalize();
    let z = (knuckles - x * knuckles.dot(x)).normalize_or_else(|| x.any_orthonormal_vector());
    Mat4::from_cols(x.extend(0.0), z.cross(x).extend(0.0), z.extend(0.0), palm.extend(1.0))
}

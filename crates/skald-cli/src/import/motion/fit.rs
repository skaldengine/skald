//! Übertragen auf das gemeinsame Skelett. Arme und Beine zeigen genau dorthin, wohin sie in der Aufnahme zeigen. Was
//! übrig bleibt, ist je Knochen eine feste Drehung um ihn selbst; sie kommt aus einer Haltung, in der die Figur
//! aufrecht steht, und an Knie und Ellbogen aus der Achse, um die sie sich wirklich beugen.
use super::{
    bones::Bones,
    source::{Place, Source},
};
use anyhow::{Result, ensure};
use glam::{Mat3, Quat, Vec3};
use skald_asset::motion::{BonePose, Human as H, Skeleton};

/// Knöchel über dem Boden, wenn die Figur steht
pub const ANKLE: f32 = 0.085;

pub struct Fit {
    pub skel: Skeleton,
    bones: Bones,
    /// Dreht unseren Knochen in den der Datei
    turn: [Quat; H::COUNT],
    /// Unsere Beinlänge zu der in der Datei
    pub size: f32,
    /// Knöchel in der Datei über deren Nullpunkt, wenn die Figur steht
    pub floor: f32,
    up: Quat,
}
/// Haltung in der Welt der Datei, aber so groß wie unser Skelett: Hüfte, Drehungen, Fußgelenke
pub struct Placed {
    pub rot: [Quat; H::COUNT],
    pub root: Vec3,
    pub ankle: [Vec3; 2],
}

fn arc(a: Vec3, b: Vec3) -> Quat {
    Quat::from_rotation_arc(a.normalize_or(Vec3::Y), b.normalize_or(Vec3::Y))
}
impl Fit {
    /// `stand`: Haltung, in der die Figur aufrecht steht und die Arme hängen oder seitlich ausgestreckt sind
    pub fn new(s: &Source, bones: Bones, stand: &[Place]) -> Result<Self> {
        let g = |k: usize| stand[bones[k].unwrap()];
        let feet = (g(H::FOOT[0]).1 + g(H::FOOT[1]).1) * 0.5;
        // Welche Achse zeigt nach oben?
        let tall = g(H::HEAD).1 - feet;
        let k = (0..3).max_by(|a, b| tall[*a].abs().total_cmp(&tall[*b].abs())).unwrap();
        let axis = Vec3::AXES[k] * tall[k].signum();
        ensure!(
            tall.normalize_or_zero().dot(axis) > 0.9,
            "the reference pose is not upright. Choose one with `ref` where the figure stands"
        );
        let up = arc(axis, Vec3::Y);
        let p = |k: usize| up * g(k).1;
        let right = p(H::LEG[1]) - p(H::LEG[0]) + (p(H::ARM[1]) - p(H::ARM[0])) * 0.5;
        let right = right.with_y(0.0).normalize_or(Vec3::X);
        // Vorne ist −z, rechts +x
        let face = Quat::from_mat3(&Mat3::from_cols(right, Vec3::Y, right.cross(Vec3::Y)));
        let skel = Skeleton::human();
        let mut turn = [Quat::IDENTITY; H::COUNT];
        let mut want = [face; H::COUNT];
        for k in 0..2 {
            let mut aim = |i: usize, j: usize| want[i] = face * arc(skel.offset[j], face.inverse() * (p(j) - p(i)));
            if bones[H::CLAV[k]].is_some() {
                aim(H::CLAV[k], H::ARM[k]);
            }
            for (a, b) in [(H::ARM, H::FORE), (H::FORE, H::HAND), (H::LEG, H::SHIN), (H::SHIN, H::FOOT)] {
                aim(a[k], b[k]);
            }
            (want[H::HAND[k]], want[H::FINGERS[k]]) = (want[H::FORE[k]], want[H::FORE[k]]);
            if bones[H::TOE[k]].is_some() {
                let to = face.inverse() * (p(H::TOE[k]) - p(H::FOOT[k]));
                let yaw = |v: Vec3| (-v.x).atan2(-v.z);
                want[H::FOOT[k]] = face * Quat::from_rotation_y(yaw(to) - yaw(skel.offset[H::TOE[k]]));
            }
            want[H::TOE[k]] = want[H::FOOT[k]];
        }
        for i in 0..H::COUNT {
            if let Some(b) = bones[i] {
                turn[i] = (up * stand[b].0).inverse() * want[i];
            }
        }
        let long = |v: &[Place]| -> f32 {
            let d = |a: usize, b: usize| v[bones[a].unwrap()].1.distance(v[bones[b].unwrap()].1);
            (0..2).map(|k| d(H::LEG[k], H::SHIN[k]) + d(H::SHIN[k], H::FOOT[k])).sum::<f32>() * 0.5
        };
        let own = skel.offset[H::SHIN[0]].length() + skel.offset[H::FOOT[0]].length();
        let size = own / long(stand).max(1e-6);
        let mut f = Self { skel, bones, turn, size, floor: 0.0, up };
        for k in 0..2 {
            f.hinge(s, [H::LEG[k], H::SHIN[k], H::FOOT[k]], Vec3::X);
            let arm = f.skel.offset[H::FORE[k]].normalize();
            f.hinge(s, [H::ARM[k], H::FORE[k], H::HAND[k]], arm.cross(Vec3::NEG_Z));
        }
        f.floor = f.find_floor(s, stand);
        Ok(f)
    }
    /// Knie und Ellbogen beugen sich um eine Achse. Sie steht in der Bewegung und verrät, wie der Oberschenkel um sich
    /// selbst gedreht ist. `own`: dieselbe Achse in unserem Skelett
    fn hinge(&mut self, s: &Source, [a, b, c]: [usize; 3], own: Vec3) {
        let [ia, ib, ic] = [a, b, c].map(|k| self.bones[k].unwrap());
        let dir = |f: &[Place]| (f[ia].0.inverse() * (f[ic].1 - f[ib].1)).normalize_or_zero();
        let long = |f: &[Place]| (f[ia].0.inverse() * (f[ib].1 - f[ia].1)).normalize_or_zero();
        // Achse, zu der alle Richtungen senkrecht stehen: gewichtete Summe der Kreuzprodukte mit dem Oberschenkel
        let guess = self.turn[a] * own;
        let mut sum = Vec3::ZERO;
        let (mut all, mut n) = (0.0, 0.0);
        for f in s.frames.iter().step_by((s.frames.len() / 2000).max(1)) {
            let x = long(f).cross(dir(f));
            let bent = x.length();
            if bent > 0.35 {
                sum += if x.dot(guess) < 0.0 { -x } else { x };
                (all, n) = (all + bent, n + 1.0);
            }
        }
        // Nur, wenn sich das Gelenk oft genug und immer in derselben Ebene beugt
        if n < 20.0 || sum.length() / all < 0.93 {
            return;
        }
        let axis = sum.normalize();
        let bone = self.turn[a] * self.skel.offset[b].normalize();
        let flat = |v: Vec3| (v - bone * v.dot(bone)).normalize_or_zero();
        let (from, to) = (flat(guess), flat(axis));
        if from == Vec3::ZERO || to == Vec3::ZERO {
            return;
        }
        let angle = from.cross(to).dot(bone).atan2(from.dot(to)).clamp(-0.9, 0.9);
        self.turn[a] = (Quat::from_axis_angle(bone, angle) * self.turn[a]).normalize();
        if a == H::LEG[0] || a == H::LEG[1] {
            // Der Unterschenkel hängt am selben Scharnier
            let bone = self.turn[b] * self.skel.offset[c].normalize();
            self.turn[b] = (Quat::from_axis_angle(bone, angle) * self.turn[b]).normalize();
        }
    }
    /// Höhe des Knöchels, wenn der Fuß flach steht. Im Laufen steht nur der Ballen still, dann zählt er
    fn find_floor(&self, s: &Source, stand: &[Place]) -> f32 {
        let mut all: Vec<(f32, f32)> = vec![];
        for k in 0..2 {
            let ankle = self.bones[H::FOOT[k]].unwrap();
            let mut joints = vec![(ankle, 0.0)];
            if let Some(t) = self.bones[H::TOE[k]] {
                joints.push((t, (self.up * (stand[ankle].1 - stand[t].1)).y));
            }
            for (i, lift) in joints {
                for w in s.frames.windows(2) {
                    let (a, b) = (self.up * w[0][i].1, self.up * w[1][i].1);
                    all.push((a.distance(b) * s.rate * self.size, b.y + lift));
                }
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let slow = all.partition_point(|a| a.0 < 0.25).max(all.len() / 25).max(1);
        let mut y: Vec<f32> = all[..slow].iter().map(|a| a.1).collect();
        let n = y.len() / 5;
        *y.select_nth_unstable_by(n, f32::total_cmp).1
    }
    pub fn place(&self, f: &[Place]) -> Placed {
        let at = |k: usize| self.bones[k].map(|b| self.up * f[b].1);
        // Höhen zählen ab dem Knöchel im Stand
        let to = |p: Vec3| Vec3::new(p.x, p.y - self.floor, p.z) * self.size + Vec3::Y * ANKLE;
        let mut rot = [Quat::IDENTITY; H::COUNT];
        for i in 0..H::COUNT {
            rot[i] = match self.bones[i] {
                Some(b) => (self.up * f[b].0 * self.turn[i]).normalize(),
                None if i == H::SPINE => rot[H::HIPS],
                None => rot[self.skel.parent[i] as usize],
            };
        }
        if self.bones[H::SPINE].is_none() {
            rot[H::SPINE] = rot[H::HIPS].slerp(rot[H::CHEST], 0.5);
        }
        if self.bones[H::NECK].is_none() {
            rot[H::NECK] = rot[H::CHEST].slerp(rot[H::HEAD], 0.5);
        }
        let hip = to((at(H::LEG[0]).unwrap() + at(H::LEG[1]).unwrap()) * 0.5);
        let mid = (self.skel.offset[H::LEG[0]] + self.skel.offset[H::LEG[1]]) * 0.5;
        Placed { root: hip - rot[H::HIPS] * mid, rot, ankle: H::FOOT.map(|k| to(at(k).unwrap())) }
    }
    /// Haltung zum Weg `(ort, richtung)` mit Füßen genau dort, wo die Aufnahme sie hat
    pub fn pose(&self, p: &Placed, at: Vec3, yaw: Quat) -> BonePose {
        let mut rot = p.rot;
        for k in 0..2 {
            let (l, s) = (H::LEG[k], H::SHIN[k]);
            let hip = p.root + rot[H::HIPS] * self.skel.offset[l];
            let (a, b) = reach(hip, p.ankle[k], [rot[l] * self.skel.offset[s], rot[s] * self.skel.offset[H::FOOT[k]]]);
            rot[l] = (a * rot[l]).normalize();
            rot[s] = (b * rot[s]).normalize();
        }
        let back = yaw.inverse();
        let local = (0..H::COUNT).map(|i| match self.skel.parent[i] {
            q if q < 0 => (back * rot[i]).normalize(),
            q => (rot[q as usize].inverse() * rot[i]).normalize(),
        });
        BonePose { root: back * (p.root - at), rot: local.collect() }
    }
}
/// Zwei Glieder so drehen, dass ihr Ende auf `to` liegt. Die Ebene des Knicks bleibt
fn reach(from: Vec3, to: Vec3, [a, b]: [Vec3; 2]) -> (Quat, Quat) {
    let (la, lb) = (a.length(), b.length());
    let d = to - from;
    let l = d.length().min((la + lb) * 0.9995).max((la - lb).abs() + 1e-3);
    let (dir, old) = (d.normalize_or(Vec3::NEG_Y), (a + b).normalize_or(Vec3::NEG_Y));
    let out = arc(old, dir) * (a - old * a.dot(old));
    let out = (out - dir * out.dot(dir)).normalize_or(dir.any_orthonormal_vector());
    let x = (la * la - lb * lb + l * l) / (2.0 * l);
    let knee = dir * x + out * (la * la - x * x).max(0.0).sqrt();
    (arc(a, knee), arc(b, dir * l - knee))
}

use super::{
    animator::{Animator, Frame},
    legs::Foot,
    math::{FWD, turn_to},
    pose::Pose,
    rock::Rock,
};
use crate::scene::quat_deg;
use glam::{Quat, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Grip {
    pub at: Vec3,
    pub out: Vec3,
    pub up: Vec3,
    pub bend: f32,
    pub round: f32,
    pub w: f32,
}
impl Default for Grip {
    fn default() -> Self {
        Self { at: Vec3::ZERO, out: Vec3::Z, up: Vec3::Y, bend: 0.0, round: 0.0, w: 0.0 }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Hold {
    pub hand: [Grip; 2],
    pub foot: [Grip; 2],
    pub body: Quat,
    pub point: f32,
    pub floor: f32,
    pub rock: [Option<Rock>; 4],
    pub walks: bool,
}
const PALM: f32 = 0.088;
const THICK: f32 = 0.028;
const BALL: f32 = 0.145;

impl Grip {
    pub(super) fn wrist(&self, rest: Vec3, s: f32, u: f32) -> (Quat, Vec3) {
        let out = self.out.normalize_or(Vec3::Z);
        let up = (self.up - out * self.up.dot(out)).normalize_or(Vec3::Y);
        let thumb = up.cross(out) * -s;
        (turn_to((thumb, up), (FWD, rest)), self.at - up * PALM * u + out * THICK * u)
    }
    pub fn joint(&self, hand: bool, high: f32, u: f32) -> Vec3 {
        if hand {
            let out = self.out.normalize_or(Vec3::Z);
            let up = (self.up - out * self.up.dot(out)).normalize_or(Vec3::Y);
            return self.at - up * PALM * u + out * THICK * u;
        }
        self.at - self.sole() * Vec3::new(0.0, -high, -BALL * u)
    }
    fn sole(&self) -> Quat {
        let up = self.up.normalize_or(Vec3::Y);
        let toe = (-self.out - up * -self.out.dot(up)).normalize_or(Vec3::NEG_Z);
        turn_to((toe, up), (FWD, Vec3::Y))
    }
}

impl Animator {
    pub fn span(&self, k: usize, scale: f32) -> (Vec3, f32, f32) {
        let l = if k < 2 { &self.rig.arm[k] } else { &self.rig.leg[k - 2] };
        let hip = self.rig.spine[0];
        let root = if k < 2 {
            self.global[l.a].1
        } else {
            let (q, p) = self.global[hip];
            p + q * (self.rig.bind[l.a] - self.rig.bind[hip]) * scale
        };
        (root, (l.la + l.lb) * scale, self.rig.ankle * scale)
    }
    pub fn from_hip(&self, k: usize) -> Vec3 {
        let l = if k < 2 { &self.rig.arm[k] } else { &self.rig.leg[k - 2] };
        self.rig.bind[l.a] - self.rig.bind[self.rig.spine[0]]
    }
    pub(super) fn hold_feet(&mut self, f: &Frame, pose: &Pose, h: &Hold) -> [Foot; 2] {
        [0, 1].map(|k| {
            let s = if k == 0 { -1.0 } else { 1.0 };
            let high = f.rig.ankle * f.i.scale;
            let free = f.ry * quat_deg([pose.foot_yaw[k], -h.point, 0.0]);
            let mut hung = f.root(pose.foot[k] * f.u + Vec3::Y * high);
            hung.y = hung.y.max(h.floor.max(h.rock[2 + k].map_or(f32::MIN, |r| r.over(hung))) + high);
            let g = &h.foot[k];
            let sole = g.sole();
            let stood = g.at - sole * Vec3::new(0.0, -high, -BALL * f.u);
            let (rot, ankle) = (free.slerp(sole, g.w), hung.lerp(stood, g.w));
            let side = f.ry * Vec3::X * s;
            let bent = side * 0.75 + g.out * 0.55 + f.ry * Vec3::Y * 0.35;
            let splay = Quat::from_rotation_y((-pose.knee[k] * s).to_radians());
            let pole = (f.ry * splay * Vec3::new(0.0, 0.1, -1.0)).lerp(bent, g.w);
            self.land_later(k, ankle, high, f.i.yaw);
            Foot { ankle, level: f.i.pos.y, rot, flat: rot, heel: 0.0, pole: Some(pole) }
        })
    }
}

//! Halt an der Welt: Hände und Füße liegen genau auf Kanten, Sprossen, Seilen und Griffen, der Leib darf jede Lage haben.
use super::{
    animator::{Animator, Frame},
    legs::Foot,
    math::{FWD, turn_to},
    pose::Pose,
};
use crate::scene::quat_deg;
use glam::{Quat, Vec3};

/// Eine Stelle, an der eine Hand oder ein Fuß anliegt
#[derive(Clone, Copy, Debug)]
pub struct Grip {
    /// Hand: Punkt unter den Fingergrundgelenken. Fuß: Punkt unter dem Ballen
    pub at: Vec3,
    /// Weg von der Wand, der Handrücken zeigt dorthin
    pub out: Vec3,
    /// Hand: wohin die Finger zeigen. Fuß: Senkrechte der Trittfläche
    pub up: Vec3,
    /// Um so viel Grad krümmen sich die Finger
    pub bend: f32,
    /// 0 = die Haltung der Animation, 1 = genau hier
    pub w: f32,
}
impl Default for Grip {
    fn default() -> Self {
        Self { at: Vec3::ZERO, out: Vec3::Z, up: Vec3::Y, bend: 0.0, w: 0.0 }
    }
}
/// Halt eines ganzen Körpers
#[derive(Clone, Copy, Debug)]
pub struct Hold {
    /// Links, rechts
    pub hand: [Grip; 2],
    pub foot: [Grip; 2],
    /// Lage des Leibs, statt nur seiner Blickrichtung
    pub body: Quat,
    /// So weit sind freie Füße gestreckt, Grad
    pub point: f32,
    /// Nur die Hände haben Halt, die Füße gehen wie immer
    pub walks: bool,
}
/// Abstand der Handwurzel von den Grundgelenken und Dicke der Hand, bei 1,80 m
const PALM: f32 = 0.088;
const THICK: f32 = 0.028;
/// Vom Knöchel nach vorn bis unter den Ballen
const BALL: f32 = 0.145;

impl Grip {
    /// Handwurzel und Drehung der Hand. `rest`: Richtung vom Unterarm zur Hand in Ruhe, `s`: −1 links, 1 rechts
    pub(super) fn wrist(&self, rest: Vec3, s: f32, u: f32) -> (Quat, Vec3) {
        let out = self.out.normalize_or(Vec3::Z);
        let up = (self.up - out * self.up.dot(out)).normalize_or(Vec3::Y);
        // Der Daumen zeigt zur anderen Hand
        let thumb = up.cross(out) * -s;
        (turn_to((thumb, up), (FWD, rest)), self.at - up * PALM * u + out * THICK * u)
    }
    /// Drehung des Fußes: Zehen zur Wand, Sohle auf der Trittfläche
    fn sole(&self) -> Quat {
        let up = self.up.normalize_or(Vec3::Y);
        let toe = (-self.out - up * -self.out.dot(up)).normalize_or(Vec3::NEG_Z);
        turn_to((toe, up), (FWD, Vec3::Y))
    }
}

impl Animator {
    /// Füße ohne Boden: aus der Haltung, in der Lage des Leibs, und so weit wie verlangt an ihrem Halt.
    pub(super) fn hold_feet(&mut self, f: &Frame, pose: &Pose, h: &Hold) -> [Foot; 2] {
        [0, 1].map(|k| {
            let s = if k == 0 { -1.0 } else { 1.0 };
            let high = f.rig.ankle * f.i.scale;
            let free = f.ry * quat_deg([pose.foot_yaw[k], -h.point, 0.0]);
            let hung = f.root(pose.foot[k] * f.u + Vec3::Y * high);
            let g = &h.foot[k];
            let sole = g.sole();
            let stood = g.at - sole * Vec3::new(0.0, -high, -BALL * f.u);
            let (rot, ankle) = (free.slerp(sole, g.w), hung.lerp(stood, g.w));
            // Knie nach außen und von der Wand weg, sonst steckt es im Fels
            let side = f.ry * Vec3::X * s;
            let bent = side * 0.75 + g.out * 0.55 + f.ry * Vec3::Y * 0.35;
            let pole = (f.ry * Vec3::new(0.0, 0.1, -1.0)).lerp(bent, g.w);
            self.land_later(k, ankle, f.i.yaw);
            Foot { ankle, level: f.i.pos.y, rot, flat: rot, heel: 0.0, pole: Some(pole) }
        })
    }
}

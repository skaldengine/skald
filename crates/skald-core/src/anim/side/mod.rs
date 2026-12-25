mod fingers;
mod fists;
mod springs;
#[cfg(test)]
mod tests;
mod things;
mod twist;

pub use fists::{Fists, Grasp};
pub(super) use springs::{Springs, like};
pub(super) use twist::angle;

use super::{
    animator::{Animator, Frame},
    math::{FWD, mix},
    own::Stage,
    rig::Rig,
};
use glam::{Quat, Vec3};
use skald_asset::motion::slot;
use skald_body::spring::{Spring, SpringDesc};

const LOOSE: f32 = 0.35;

#[derive(Clone, Debug)]
pub(super) struct Helper {
    pub bone: usize,
    pub way: Way,
}
#[derive(Clone, Debug)]
pub(super) enum Way {
    Between { a: usize, b: usize, t: f32 },
    Along { limb: usize, end: usize, axis: Vec3, t: f32 },
    Against { limb: usize, up: usize, axis: Vec3, t: f32 },
    Finger { hand: usize, axis: Vec3, joint: usize, much: f32, finger: usize, size: [f32; 3], whole: bool },
    Palm { hand: usize, finger: usize },
    Knuckle { hand: usize, finger: usize, axis: Vec3, much: f32 },
}
impl Way {
    fn hangs_on_hand(&self) -> bool {
        matches!(self, Way::Finger { .. } | Way::Palm { .. } | Way::Knuckle { .. })
    }
}
impl Helper {
    pub fn find(r: &Rig) -> Vec<Self> {
        let mut v = twist::find(r);
        v.extend(fingers::find(r));
        v.sort_by_key(|h| h.bone);
        v.dedup_by_key(|h| h.bone);
        v
    }
    pub fn tips(r: &Rig) -> Vec<(usize, usize)> {
        let turns = |b: usize| r.helpers.iter().any(|h| h.bone == b && !h.way.hangs_on_hand());
        let firm = |b: usize| r.loose.binary_search(&b).is_ok() && !turns(b);
        let hang = |b: usize| twist::above(r, b).find(|p| !firm(*p)).map(|p| (b, p));
        r.loose.iter().filter(|b| firm(**b)).filter_map(|b| hang(*b)).collect()
    }
    fn turn(&self, own: Quat, global: &[(Quat, Vec3)], fists: &Fists) -> Quat {
        match self.way {
            Way::Between { a, b, t } => global[a].0.slerp(global[b].0, t),
            Way::Along { limb, end, axis, t } => {
                let q = global[limb].0;
                q * Quat::from_axis_angle(axis, twist::angle(q.inverse() * global[end].0, axis) * t)
            }
            Way::Against { limb, up, axis, t } => {
                let q = global[limb].0;
                q * Quat::from_axis_angle(axis, -twist::angle(global[up].0.inverse() * q, axis) * t)
            }
            Way::Finger { hand, axis, joint, much, finger, size, whole } => {
                let thumb = finger == 0;
                let (free, (w, r)) = (fingers::bend(fists.now[hand], joint, thumb) * much, fists.wrap[hand]);
                let a = if w > 0.0 && !thumb { mix(free, fingers::wrap(r, size, joint), w) } else { free };
                let bent = Quat::from_axis_angle(axis, a);
                own * fists.taken(bent, hand, |h| match whole && joint == 0 {
                    true => h[slot(hand, finger, 0)] * h[slot(hand, finger, 1)],
                    false => h[slot(hand, finger, joint + 1)],
                })
            }
            Way::Palm { hand, finger } => own * fists.taken(Quat::IDENTITY, hand, |h| h[slot(hand, finger, 0)]),
            Way::Knuckle { hand, finger, axis, much } => {
                let bent = Quat::from_axis_angle(axis, fingers::bend(fists.now[hand], 0, false) * much);
                own * Quat::IDENTITY.slerp(fists.taken(bent, hand, |h| h[slot(hand, finger, 1)]), 0.5)
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Side {
    pub fists: Fists,
    pub held: [(String, Option<f32>); 2],
    springs: Vec<(SpringDesc, Spring)>,
    pub things: things::Loose,
}

impl Animator {
    pub(super) fn hang_rest(&mut self, f: &Frame) {
        let rig = f.rig;
        if !rig.helpers.is_empty() || self.side.fists.busy() {
            self.side.fists.step(f.dt, rig.unit());
            self.close_hands(rig);
        }
        let mut help = rig.helpers.iter().peekable();
        for &b in &rig.loose {
            self.global[b] = if rig.parent[b] < 0 {
                (f.ry, f.i.pos + f.ry * (rig.bind[b] * f.i.scale))
            } else {
                let p = rig.parent[b] as usize;
                let (q, t) = self.global[p];
                (q, t + q * f.off(b, p))
            };
            self.sheathe(b, f);
            if let Some(h) = help.next_if(|h| h.bone == b) {
                self.global[b].0 = h.turn(self.global[b].0, &self.global, &self.side.fists).normalize();
            }
        }
        self.play_own(&Stage { rig, i: f.i, dt: f.dt, ry: f.ry, fixed: &[] });
        if !self.worn {
            self.swing(f);
        }
    }
    fn close_hands(&mut self, rig: &Rig) {
        let (now, led) = (self.side.fists.now, self.side.fists.led);
        for k in 0..2 {
            let (Some(e), true) = (rig.arm[k].end, led[k] > 0.0) else { continue };
            let s = if k == 0 { -1.0 } else { 1.0 };
            let q = self.global[rig.arm[k].c].0 * Quat::from_axis_angle(FWD, s * (now[k] - LOOSE) * 1.2);
            self.global[e].0 = self.global[e].0.slerp(q, led[k]);
        }
    }
}

use super::{LOOSE, fingers};
use crate::anim::math::damp;
use glam::Quat;
use skald_asset::motion::Hands;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grasp {
    Fist(f32),
    Round(f32),
}
#[derive(Clone, Debug)]
pub struct Fists {
    pub own: [Option<f32>; 2],
    held: [(Option<Grasp>, u8); 2],
    pub(in crate::anim) wrap: [(f32, f32); 2],
    pub(in crate::anim) pose: [f32; 2],
    pub(in crate::anim) now: [f32; 2],
    pub(in crate::anim) led: [f32; 2],
    pub(in crate::anim) taken: Hands,
    shown: Hands,
}
impl Default for Fists {
    fn default() -> Self {
        Self {
            own: [None; 2],
            held: Default::default(),
            wrap: Default::default(),
            pose: [LOOSE; 2],
            now: [LOOSE; 2],
            led: [0.0; 2],
            taken: Hands::default(),
            shown: Hands::default(),
        }
    }
}
impl Fists {
    pub fn hold(&mut self, k: usize, what: Grasp) {
        self.held[k] = (Some(what), 3);
    }
    pub(in crate::anim) fn round(&self, k: usize) -> Option<f32> {
        match self.held[k] {
            (Some(Grasp::Round(r)), 1..) => Some(r),
            _ => None,
        }
    }
    pub(in crate::anim) fn around(r: f32) -> f32 {
        (fingers::shut(r) - LOOSE) * 1.2
    }
    pub(in crate::anim) fn from_bend(rad: f32) -> f32 {
        (LOOSE + rad / 1.2).clamp(0.0, 1.0)
    }
    pub(in crate::anim) fn bent(&self, k: usize) -> f32 {
        (self.pose[k] - LOOSE) * 1.2
    }
    pub(in crate::anim) fn taken(&self, bent: Quat, k: usize, own: impl Fn(&[Quat]) -> Quat) -> Quat {
        match self.shown.known[k] {
            w if w > 0.001 => bent.slerp(own(&self.shown.rot), w),
            _ => bent,
        }
    }
    pub(in crate::anim) fn busy(&self) -> bool {
        self.own.iter().any(Option::is_some) || self.led.iter().any(|l| *l > 0.0)
    }
    pub(in crate::anim) fn step(&mut self, dt: f32, u: f32) {
        let near = damp(38.0, dt);
        let on = [0, 1].map(|k| if self.own[k].is_some() { 0.0 } else { self.taken.known[k] });
        let last = self.shown.known;
        self.taken.known = [1.0; 2];
        self.shown.blend(&self.taken, on.map(|w| w * near));
        self.taken.known = [0.0; 2];
        self.shown.known = [0, 1].map(|k| last[k] + (on[k] - last[k]) * near);
        for k in 0..2 {
            let to = if self.own[k].is_some() { dt } else { -dt };
            self.led[k] = (self.led[k] + to / 0.15).clamp(0.0, 1.0);
            let (held, left) = &mut self.held[k];
            *left = left.saturating_sub(1);
            let held = held.filter(|_| *left > 0 && self.own[k].is_none());
            let (much, round) = match held {
                Some(Grasp::Fist(c)) => (Some(c), None),
                Some(Grasp::Round(r)) => (Some(fingers::shut(r / u.max(1e-3))), Some(r)),
                None => (self.own[k], None),
            };
            let goal = much.unwrap_or(self.pose[k]);
            self.now[k] += (goal - self.now[k]) * damp(14.0, dt);
            let (w, r) = &mut self.wrap[k];
            if let Some(to) = round {
                *r = if *w < 0.01 { to } else { *r + (to - *r) * damp(14.0, dt) };
            }
            let on = if round.is_some() { 1.0 } else { 0.0 };
            *w += (on - *w) * damp(14.0, dt);
        }
    }
}

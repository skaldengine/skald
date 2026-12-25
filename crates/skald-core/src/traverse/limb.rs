use super::ctx::{Ctx, Me, smooth};
use crate::{
    anim::{Grip, Hold},
    phys::Moved,
};
use glam::{Quat, Vec3};
use std::f32::consts::PI;

pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;
pub const FOOT: usize = 2;

#[derive(Clone, Copy, Debug)]
pub struct Limb {
    pub grip: Grip,
    from: Grip,
    to: Grip,
    pub on: u32,
    pub t: f32,
    time: f32,
    hop: f32,
}
impl Default for Limb {
    fn default() -> Self {
        let g = Grip::default();
        Self { grip: g, from: g, to: g, on: 0, t: 1.0, time: 0.2, hop: 0.0 }
    }
}
impl Limb {
    pub fn holds(&self) -> bool {
        self.t >= 1.0 && self.grip.w > 0.99
    }
    pub fn busy(&self) -> bool {
        self.t < 1.0
    }
    pub fn goal(&self) -> Grip {
        if self.busy() { self.to } else { self.grip }
    }
    pub fn reach(&mut self, to: Grip, on: u32, time: f32, hop: f32) {
        if self.grip.w <= 0.01 {
            self.grip = Grip { w: 0.0, ..to };
        }
        (self.from, self.to, self.on, self.t, self.time, self.hop) = (self.grip, to, on, 0.0, time.max(0.02), hop);
    }
    pub fn put(&mut self, to: Grip, on: u32) {
        (self.grip, self.from, self.to, self.on, self.t) = (to, to, to, on, 1.0);
    }
    pub fn free(&mut self, time: f32) {
        if self.goal().w > 0.0 {
            let to = Grip { w: 0.0, ..self.grip };
            self.reach(to, 0, time, 0.0);
        }
    }
    pub fn track(&mut self, to: Grip) {
        if self.busy() { self.to = to } else { self.grip = to }
    }
    pub fn carry(&mut self, d: Vec3) {
        [&mut self.grip, &mut self.from, &mut self.to].into_iter().for_each(|g| g.at += d);
    }
    fn ride(&mut self, m: &Moved) {
        [&mut self.grip, &mut self.from, &mut self.to].into_iter().for_each(|g| *g = moved(g, m));
    }
    fn run(&mut self, cx: &Ctx) {
        if let Some(m) = cx.carry(self.on) {
            self.ride(&m);
        }
        if !self.busy() {
            return;
        }
        self.t = (self.t + cx.dt / self.time).min(1.0);
        let k = smooth(self.t);
        let (a, b) = (&self.from, &self.to);
        let turn = |a: Vec3, b: Vec3| {
            Quat::IDENTITY.slerp(Quat::from_rotation_arc(a.normalize_or(Vec3::Y), b.normalize_or(Vec3::Y)), k) * a
        };
        let out = turn(a.out, b.out);
        self.grip = Grip {
            at: a.at.lerp(b.at, k) + out * (self.t * PI).sin() * self.hop,
            out,
            up: turn(a.up, b.up),
            bend: (a.bend + (b.bend - a.bend) * k) * (1.0 - 0.6 * (self.t * PI).sin()),
            round: if self.t > 0.75 { b.round } else { 0.0 },
            w: a.w + (b.w - a.w) * k,
        };
    }
}
pub fn moved(g: &Grip, m: &Moved) -> Grip {
    let turn = m.spin();
    Grip { at: m.carry(g.at), out: turn * g.out, up: turn * g.up, ..*g }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Limbs(pub [Limb; 4]);
impl Limbs {
    pub fn run(&mut self, cx: &Ctx) {
        self.0.iter_mut().for_each(|l| l.run(cx));
    }
    pub fn ride(&mut self, m: &Moved) {
        self.0.iter_mut().filter(|l| l.on == m.id).for_each(|l| l.ride(m));
    }
    pub fn free(&mut self, time: f32) {
        self.0.iter_mut().for_each(|l| l.free(time));
    }
    pub fn hold(&self, body: Quat, point: f32) -> Hold {
        let g = |k: usize| self.0[k].grip;
        Hold { hand: [g(0), g(1)], foot: [g(2), g(3)], body, point, floor: f32::MIN, rock: [None; 4], walks: false }
    }
    pub fn can(k: usize, g: &Grip, me: &Me, slack: f32) -> bool {
        let (root, long, high) = me.root[k];
        g.joint(k < FOOT, high, me.s).distance(me.pos + root) < long * 0.94 + slack * me.s
    }
    pub fn brake(&self, n: usize, way: Vec3, me: &Me) -> f32 {
        let part = |(k, l): (usize, &Limb)| {
            let (root, long, high) = me.root[k];
            let d = l.grip.joint(k < FOOT, high, me.s) - me.pos - root;
            if !l.holds() || d.dot(way) >= 0.0 { 1.0 } else { ((0.94 - d.length() / long) * 11.0).clamp(0.0, 1.0) }
        };
        self.0.iter().take(n).enumerate().map(part).fold(1.0, f32::min)
    }
    pub fn long(&self, k: usize, me: &Me) -> bool {
        self.0[k].holds() && !Self::can(k, &self.0[k].grip, me, -0.035)
    }
    pub fn strain(&mut self, me: &Me) {
        let next = Me { pos: me.pos + me.vel / 60.0, ..me.clone() };
        for (k, l) in self.0.iter_mut().enumerate() {
            if l.holds() && !Self::can(k, &l.grip, &next, 0.0) {
                l.free(0.2);
            }
        }
    }
    pub fn busy(&self) -> (usize, usize) {
        let n = |r: std::ops::Range<usize>| self.0[r].iter().filter(|l| l.busy()).count();
        (n(0..2), n(2..4))
    }
    pub fn may(&self, k: usize) -> bool {
        let (hands, feet) = self.busy();
        let same = if k < FOOT { hands } else { feet };
        !self.0[k].busy() && same == 0 && hands + feet < 2
    }
}

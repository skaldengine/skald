mod area;
mod bearing;
mod jolt;
mod leap;
mod strain;

pub use area::Area;
pub use strain::Strain;

use super::{
    animator::{Animator, Frame},
    legs::Foot,
    math::damp,
    motion::{RigMap, swing},
    pose::Pose,
};
use bearing::Bearing;
use glam::{Quat, Vec3};
use jolt::Jolt;
use leap::Leap;
use serde::Deserialize;
use skald_asset::motion::{BonePose, Human as H};
use std::sync::{Arc, OnceLock};
use strain::Walk;

#[derive(Clone, Copy, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LifeDesc {
    pub weight: f32,
    pub lead: f32,
    pub worn: f32,
    pub uneven: f32,
}
impl Default for LifeDesc {
    fn default() -> Self {
        Self { weight: 1.0, lead: 1.0, worn: 1.0, uneven: 1.0 }
    }
}
const SPINE: usize = 0;
const CHEST: usize = 1;
const NECK: usize = 2;
const HEAD: usize = 3;
const CLAV: [usize; 2] = [4, 5];
const ARM: [usize; 2] = [6, 7];

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Posture {
    turn: [Vec3; 8],
    pub root: Vec3,
    fold: [f32; 2],
}
impl Posture {
    pub fn lay(&self, p: &mut BonePose) {
        let put = |rot: &mut Quat, up: Quat, v: Vec3| {
            if v != Vec3::ZERO {
                *rot = (up.inverse() * Quat::from_scaled_axis(v) * up * *rot).normalize();
            }
            up * *rot
        };
        let hips = p.rot[H::HIPS];
        let spine = put(&mut p.rot[H::SPINE], hips, self.turn[SPINE]);
        let chest = put(&mut p.rot[H::CHEST], spine, self.turn[CHEST]);
        let neck = put(&mut p.rot[H::NECK], chest, self.turn[NECK]);
        put(&mut p.rot[H::HEAD], neck, self.turn[HEAD]);
        for k in 0..2 {
            let clav = put(&mut p.rot[H::CLAV[k]], chest, self.turn[CLAV[k]]);
            put(&mut p.rot[H::ARM[k]], clav, self.turn[ARM[k]]);
        }
    }
    fn lay_keys(&self, p: &mut Pose) {
        let q = Quat::from_scaled_axis;
        p.hips += self.root;
        p.spine = q(self.turn[SPINE]) * p.spine;
        p.chest = q(self.turn[CHEST]) * p.chest;
        p.head = q(self.turn[NECK] + self.turn[HEAD]) * p.head;
        for (k, s) in [(0, -1.0), (1, 1.0)] {
            let on = Vec3::new(s * 0.19, 0.0, 0.0);
            p.hand[k] = on + q(self.turn[ARM[k]]) * (p.hand[k] - on);
            p.hand[k] = p.hand[k].lerp(Vec3::new(s * 0.03, -0.40, -0.27), self.fold[k]);
        }
    }
}
pub(super) struct Beat {
    pub stands: [bool; 2],
    pub own: f32,
    pub looks: bool,
}
#[derive(Clone, Default)]
pub struct Life {
    pub desc: LifeDesc,
    pub strain: Strain,
    bearing: Bearing,
    jolt: Jolt,
    leap: Leap,
    room: f32,
    pub(super) now: Posture,
}
impl Life {
    pub(super) fn calm(&self) -> bool {
        self.strain.well() && self.jolt.rests() && self.bearing.rough < 0.15
    }
    pub(super) fn brisk(&self) -> f32 {
        self.strain.brisk * self.desc.worn.clamp(0.0, 1.5) + 0.1 * self.careful()
    }
    pub(super) fn even(&self) -> f32 {
        self.strain.hurry * self.desc.worn.clamp(0.0, 1.5) + 0.1 * self.careful()
    }
    pub(super) fn lift(&self) -> f32 {
        let tired = self.strain.tired * self.desc.worn.clamp(0.0, 1.0);
        (1.0 + 0.6 * self.careful()) * (1.0 - 0.45 * tired)
    }
    fn careful(&self) -> f32 {
        self.bearing.rough * self.desc.uneven.clamp(0.0, 2.0)
    }
    pub(super) fn explain(&self) -> Option<serde_json::Value> {
        let two = |x: f32| (f64::from(x) * 100.0).round() / 100.0;
        let s = &self.strain;
        (!self.calm()).then(|| {
            serde_json::json!({
                "tired": two(s.tired), "load": two(s.load), "sore": s.list(), "uneven": two(self.bearing.rough),
                "sinks_cm": two(-100.0 * self.now.root.y),
            })
        })
    }
}
pub fn kneel(k: usize) -> Arc<super::Clip> {
    const FILE: &str = include_str!("kneel.toml");
    static SET: OnceLock<super::ClipSet> = OnceLock::new();
    let parse = || super::ClipSet::parse(FILE, "kneel.toml", &super::motion::Libs::default());
    SET.get_or_init(|| parse().expect("kneel.toml")).0[Area::Leg(k).knee()].clone()
}

impl Animator {
    pub(super) fn live(&mut self, f: &Frame, b: &Beat) -> Posture {
        let free = f.i.hold.is_none() && self.saddle.is_none();
        let busy = !free || !self.layers.is_empty() || self.aim.is_some();
        let effort = self.breath.effort * self.breath.deep.clamp(0.0, 1.0);
        let (fresh, l) = (self.fresh, &mut self.life);
        let room = if busy { 0.0 } else { 1.0 };
        l.room = if fresh { room } else { l.room + (room - l.room) * damp(6.0, f.dt) };
        let mut out = Posture::default();
        l.bearing.step(&l.desc, f, b, (fresh, free, l.room), &mut out);
        let w = l.desc.worn * l.room;
        l.strain.step(&Walk { pace: f.i.vel.length() / f.u, stands: b.stands, effort, fresh }, w, f.dt, &mut out);
        l.jolt.step(f, &mut out);
        l.now = out;
        out
    }
    pub(super) fn live_keys(&mut self, f: &Frame, pose: &mut Pose, stands: [bool; 2]) {
        self.live(f, &Beat { stands, own: 0.0, looks: f.i.look.is_some() }).lay_keys(pose);
        let led = self.playing().any(|(c, _, w)| !c.upper && w > 0.1);
        let free = f.i.hold.is_none() && self.saddle.is_none() && !led;
        self.life.bearing.land(self.life.desc.weight, free, f);
    }
    pub(super) fn feel_ground(&mut self, f: &Frame, feet: &[Foot; 2], stands: [bool; 2]) {
        if self.life.desc.uneven > 0.0 {
            self.life.bearing.feel(f, feet, stands);
        }
    }
    pub(super) fn fold_arms(&mut self, f: &Frame, map: &RigMap) {
        for (k, s) in [(0, -1.0), (1, 1.0)] {
            let w = self.life.now.fold[k];
            let get = |i: usize| map.bone[i];
            let (Some(chest), Some(a), Some(b), Some(c)) =
                (get(H::CHEST), get(H::ARM[k]), get(H::FORE[k]), get(H::HAND[k]))
            else {
                continue;
            };
            if w < 0.01 {
                continue;
            }
            let body = self.global[chest].0;
            for (from, to, dir) in
                [(a, b, Vec3::new(s * 0.20, -0.95, -0.20)), (b, c, Vec3::new(-s * 0.65, 0.12, -0.75))]
            {
                let now = (self.global[to].1 - self.global[from].1).normalize_or(body * Vec3::NEG_Y);
                let q = Quat::from_rotation_arc(now, body * dir.normalize());
                swing(&mut self.global, &f.rig.parent, from, Quat::IDENTITY.slerp(q, w.min(1.0)));
            }
        }
    }
    pub fn flinch_at(&mut self, dir: Vec3, at: Vec3) {
        if !self.rig.human() {
            return self.flinch(dir);
        }
        let area = self.struck(at);
        self.life.jolt.hit(area, dir, at - self.global[self.rig.spine[2]].1);
    }
    pub fn kneels(&self) -> bool {
        self.current().is_some_and(|c| [0, 1].iter().any(|k| c.0 == Area::Leg(*k).knee()))
    }
}

#[cfg(test)]
mod tests;

use super::{
    super::{
        animator::{Animator, Frame},
        arms::held,
        math::{FWD, smooth, turn_to},
        side::{Fists, Grasp, angle},
    },
    feet::bend,
    map::RigMap,
    mixer::Motion,
    rail::Arm,
};
use glam::{Quat, Vec3};
use skald_asset::motion::{Human as H, SLOTS};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reach {
    pub pos: Vec3,
    pub rot: Option<Quat>,
    pub w: f32,
    pub round: Option<f32>,
    pub bar: Option<Vec3>,
}

#[derive(Clone, Copy, Debug)]
pub struct Muzzle {
    pub dir: Vec3,
    pub line: Vec3,
    pub up: Vec3,
}
#[derive(Clone, Copy, Default)]
pub struct Stock {
    at: Vec3,
    aim: Option<Muzzle>,
    w: [f32; 2],
    goal: [f32; 2],
}
impl Stock {
    pub fn active(&self) -> bool {
        self.w.iter().chain(&self.goal).any(|w| *w > 0.0)
    }
    pub fn set(&mut self, at: Option<Vec3>, aim: Option<Muzzle>) {
        self.at = at.unwrap_or(self.at);
        self.aim = aim.or(self.aim);
        self.goal = [at.is_some(), aim.is_some()].map(|on| if on { 1.0 } else { 0.0 });
    }
}

const SIDE: [f32; 2] = [-1.0, 1.0];

fn knuckles(f: &Frame, k: usize) -> Vec3 {
    let l = &f.rig.arm[k];
    (f.rig.bind[l.c] - f.rig.bind[l.b]).normalize_or(Vec3::NEG_Y)
}
fn palm(f: &Frame, k: usize) -> Vec3 {
    let s = if k == 0 { 1.0 } else { -1.0 };
    (knuckles(f, k) * 0.085 + Vec3::new(s * 0.018, 0.0, 0.0)) * f.u
}

impl Animator {
    pub(super) fn reach_hand(&mut self, f: &Frame, map: &RigMap, k: usize, r: &Reach) {
        let get = |i: usize| map.bone[i];
        let (Some(a), Some(b), Some(c)) = (get(H::ARM[k]), get(H::FORE[k]), get(H::HAND[k])) else { return };
        let w = r.w.clamp(0.0, 1.0);
        if w <= 0.0 {
            return;
        }
        let (q, p) = self.global[c];
        let rot = r.rot.map_or(q, |r| q.slerp(r, w));
        let to = p.lerp(r.pos - rot * palm(f, k), w);
        let s = SIDE[k];
        let fingers = map.bone[H::FINGERS[k]].map(|e| (e, q.inverse() * self.global[e].0));
        bend(&mut self.global, [a, b, c], to, f.ry * Vec3::new(s * 0.5, -0.8, 0.3), 0.985);
        self.global[c].0 = rot;
        if let Some((e, was)) = fingers {
            let curl = r.round.map_or(0.0, |x| Fists::around(x / f.u.max(1e-3)));
            let now = was.slerp(Quat::from_axis_angle(FWD, s * curl), w);
            self.global[e] = ((rot * now).normalize(), self.global[c].1 + rot * f.off(e, c));
        }
    }
    pub(super) fn grip_both(&mut self, f: &Frame, map: &RigMap, w: f32) {
        let l = &f.rig.arm;
        let (q, p) = self.global[l[1].c];
        let rod = q * FWD;
        let pos = p + q * palm(f, 1) - rod * f.i.second * f.u;
        let elbow = self.global[l[0].b].1;
        let rot = turn_to((rod, pos - elbow), (FWD, knuckles(f, 0)));
        self.reach_hand(f, map, 0, &Reach { pos, rot: Some(rot), w, round: self.gripped(f), bar: None });
    }
    fn gripped(&self, f: &Frame) -> Option<f32> {
        Some(self.side.fists.round(1).unwrap_or(0.017) * f.i.scale)
    }
    pub(super) fn lead_hand(&mut self, f: &Frame, m: &mut Motion, k: usize, dt: f32) {
        let (Some(a), l) = (m.map.bone[H::ARM[k]], &f.rig.arm[k]) else { return };
        let arm = Arm {
            shoulder: self.global[a].1,
            long: (l.la + l.lb) * f.i.scale + 0.085 * f.u,
            vel: f.i.vel,
            ahead: f.ry * FWD,
            u: f.u,
            knuckles: knuckles(f, k),
        };
        let Some((mut r, firm)) = m.holding(k, &arm, dt) else { return };
        if let Some(x) = r.round {
            let q = r.rot.unwrap_or(self.global[f.rig.arm[k].c].0);
            r.pos += q * Vec3::X * SIDE[k] * (x - 0.014 * f.u).max(0.0);
            if firm && r.w > 0.5 {
                self.side.fists.hold(k, Grasp::Round(x / f.i.scale.max(1e-3)));
            }
        }
        if r.bar.is_none() {
            self.stretch_to(f, &m.map, k, r.pos, r.w);
        }
        self.reach_hand(f, &m.map, k, &r);
    }
    pub(super) fn hold_stock(&mut self, f: &Frame, map: &RigMap, s: &mut Stock, dt: f32) {
        for k in 0..2 {
            s.w[k] += (s.goal[k] - s.w[k]).clamp(-dt / 0.14, dt / 0.14);
        }
        if let Some(a) = s.aim.filter(|_| s.w[1] > 0.0) {
            let (q, p) = self.global[f.rig.arm[1].c];
            let fist = held(FWD, knuckles(f, 1), Vec3::ZERO);
            let rest = (fist.transform_vector3(a.line), fist.transform_vector3(a.up));
            let rot = turn_to((a.dir, Vec3::Y), rest);
            let pos = p + q * palm(f, 1);
            let r = Reach { pos, rot: Some(rot), w: smooth(s.w[1]), round: self.gripped(f), bar: None };
            self.reach_hand(f, map, 1, &r);
        }
        if s.w[0] > 0.0 {
            self.grip_stock(f, map, s.at, smooth(s.w[0]));
        }
    }
    fn grip_stock(&mut self, f: &Frame, map: &RigMap, at: Vec3, w: f32) {
        let l = &f.rig.arm;
        let (q, p) = self.global[l[1].c];
        let gun = held(q * FWD, q * knuckles(f, 1), p + q * palm(f, 1));
        let pos = gun.transform_point3(at * f.u);
        let elbow = self.global[l[0].b].1;
        let arm = (pos - elbow).normalize_or(f.ry * FWD);
        let (rod, along) = if at.length() > 0.12 {
            (gun.transform_vector3(at).normalize(), gun.transform_vector3(Vec3::Y) + arm * 0.6)
        } else {
            (q * FWD, arm)
        };
        let rot = turn_to((rod, along), (FWD, knuckles(f, 0)));
        self.reach_hand(f, map, 0, &Reach { pos, rot: Some(rot), w, round: self.gripped(f), bar: None });
    }
    pub(super) fn write_fists(&self, m: &mut Motion) {
        for (k, i) in H::FINGERS.into_iter().enumerate() {
            if m.map.skel.len() == H::COUNT && m.map.bone[i].is_none() {
                m.key.rot[i] = Quat::from_axis_angle(FWD, SIDE[k] * self.side.fists.bent(k));
            }
        }
    }
    pub(super) fn read_fists(&mut self, m: &Motion) {
        if self.rig.helpers.is_empty() || m.now.rot.len() != H::COUNT {
            return;
        }
        let left = m.two.x.x.max(if m.stock.active() { 1.0 } else { 0.0 });
        for (k, i) in H::FINGERS.into_iter().enumerate() {
            let c = Fists::from_bend(angle(m.now.rot[i], FWD) * SIDE[k]);
            self.side.fists.pose[k] = if k == 0 { c.max(0.8 * left) } else { c };
        }
        let taken = &mut self.side.fists.taken;
        taken.copy(&m.now.hands);
        for (k, half) in taken.rot.chunks_mut(SLOTS / 2).enumerate() {
            m.map.fit_hand(k, half);
        }
        taken.known[0] *= 1.0 - left;
        for (known, h) in taken.known.iter_mut().zip(&m.hold) {
            *known *= 1.0 - h.map_or(0.0, |h| h.w);
        }
    }
    pub(super) fn follow_things(&mut self, m: &Motion, cut: bool, dt: f32) {
        let mut now = m.now.things;
        now.at[0] = m.map.fit_thing(now.at[0]);
        now.known[0] *= 1.0 - m.hold[1].map_or(0.0, |h| h.w);
        let fresh = self.fresh;
        self.side.things.step(&now, cut, fresh, dt);
    }
    pub(super) fn hold_weapons(&mut self, f: &Frame) {
        for k in 0..2 {
            let (q, p) = self.global[f.rig.arm[k].c];
            self.weapon[k] = held(q * FWD, q * knuckles(f, k), p + q * palm(f, k));
        }
    }
}
impl Animator {
    pub(super) fn reach_foot(&mut self, f: &Frame, map: &RigMap, k: usize, r: &Reach) {
        let get = |i: usize| map.bone[i];
        let (Some(a), Some(b), Some(c)) = (get(H::LEG[k]), get(H::SHIN[k]), get(H::FOOT[k])) else { return };
        let w = r.w.clamp(0.0, 1.0);
        let (q, p) = self.global[c];
        let rot = r.rot.map_or(q, |r| q.slerp(r, w));
        let ball = map.bone[H::TOE[k]].map_or(Vec3::new(0.0, -0.055, -0.14) * f.u, |t| f.off(t, c));
        let ahead = self.global[a].0 * Vec3::NEG_Z;
        bend(&mut self.global, [a, b, c], p.lerp(r.pos - rot * ball, w), ahead, 0.985);
        self.global[c].0 = rot;
        if let Some(t) = map.bone[H::TOE[k]] {
            self.global[t] = (rot, self.global[c].1 + rot * ball);
        }
    }
}

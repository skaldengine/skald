use super::{Car, Pedals};
use crate::{smooth, surface::Surface};
use serde::{Deserialize, Serialize};

const FEET: f32 = 1.4;
const HANDS: f32 = 0.006;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Help {
    pub abs: f32,
    pub traction: f32,
    pub stability: f32,
    pub steer: f32,
}
impl Help {
    pub fn level(h: f32) -> Self {
        let (low, high) = ((h * 2.0).clamp(0.0, 1.0), (h * 2.0 - 1.0).clamp(0.0, 1.0));
        Self { abs: low, traction: low, stability: high, steer: low }
    }
    pub fn overall(&self) -> f32 {
        if self.stability > 0.0 { 0.5 + self.stability * 0.5 } else { self.abs * 0.5 }
    }
}

impl Car {
    pub fn on_wheels(&self) -> bool {
        self.desc.lean.is_none() && self.desc.belts.is_none()
    }
    pub(super) fn feet(&self) -> (f32, f32) {
        let Pedals { throttle, brake, .. } = self.pedals;
        let (t, b) = if self.auto && self.s.gear < 0 { (brake, throttle) } else { (throttle, brake) };
        let still = self.auto && !self.pivots() && t < 0.02 && self.s.vel.length() < 0.6 && self.s.air == 0.0;
        let t = t.min(((self.cap - self.speed()) * 0.7).clamp(0.0, 1.0));
        let t = if self.desc.lean.is_some() && self.s.gear < 0 {
            t.min(((FEET + self.speed()) * 1.5).clamp(0.0, 1.0))
        } else {
            t
        };
        let (t, b) = match &self.desc.lean {
            None => (t, b),
            Some(_) if self.s.down => (0.0, 1.0),
            Some(_) => self.both_wheels(t, b),
        };
        (t.clamp(0.0, 1.0), b.clamp(0.0, 1.0).max(if still { 0.3 } else { 0.0 }))
    }
    pub(super) fn steering(&mut self, ground: &Surface, h: f32) {
        let lock = self.desc.steering.lock.to_radians();
        let input = self.pedals.steer.clamp(-1.0, 1.0);
        let local = self.s.rot.inverse() * self.s.vel;
        let spin = self.s.rot.inverse() * self.s.spin;
        let (ahead, arm) = (-local.z, -self.fixed.hub[0].z);
        let direct = self.pedals.direct && !self.pedals.pilot;
        let mut want = input * lock;
        let fast = smooth(4.0, 11.0, ahead);
        if fast > 0.0 && self.help.steer > 0.0 && !self.pedals.pilot && !direct {
            let course = ((local.x - spin.y * arm) / ahead).atan().clamp(-lock, lock);
            let best = self.tyres[0].best(ground).y.atan();
            let room = best * 1.08 + smooth(25.0, 6.0, ahead) * 0.1;
            let rest = course * (0.25 * self.help.steer + 0.55 * self.help.stability);
            let ends = [(course - room).max(-lock), (course + room).min(lock)];
            let end = if input < 0.0 { ends[0] } else { ends[1] };
            let soft = rest + (end - rest) * input.abs();
            want += (soft - want) * fast * self.help.steer;
        }
        let most = lock * 2.0 / self.desc.steering.turns.max(0.5) * 2.6 * (1.0 + 0.4 * self.help.stability) * h;
        self.s.steer = if direct {
            self.s.steer + (want - self.s.steer) * (1.0 - (-h / HANDS).exp())
        } else {
            (self.s.steer + (want - self.s.steer).clamp(-most, most)).clamp(-lock, lock)
        };
        let (l, bent) = (self.desc.wheelbase, self.bent());
        for i in 0..4 {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let toe = -side * self.desc.axle(i).toe.to_radians();
            let turn = if i < 2 {
                let s = self.s.steer;
                let inner = (s.tan() * l / (l - side * self.desc.front.track * 0.5 * s.tan())).atan();
                s + (inner - s) * self.desc.steering.ackermann + bent
            } else {
                0.0
            };
            self.s.wheels[i].steer = turn + toe;
        }
    }
    pub(super) fn steady(&self) -> [f32; 4] {
        let k = self.help.stability.max(if self.pedals.pilot { 0.4 } else { 0.0 });
        let local = self.s.rot.inverse() * self.s.vel;
        let v = -local.z;
        if k <= 0.0 || v < 6.0 || self.s.air > 0.0 || !self.on_wheels() {
            return [0.0; 4];
        }
        let grip = self.grip.iter().sum::<f32>() / self.desc.mass;
        let turn = -(self.s.rot.inverse() * self.s.spin).y;
        let want = v * self.s.steer.tan() / (self.desc.wheelbase + 0.0028 * v * v);
        let most = (0.95 * grip / v).max(0.0);
        let off = turn - want.clamp(-most, most);
        let moment = (off.abs() - 0.04).max(0.0) * self.fixed.inertia.y * 7.0 * k;
        let mut out = [0.0; 4];
        let right = off > 0.0;
        let over = off * turn > 0.0;
        let i = match (over, right) {
            (true, true) => 0,
            (true, false) => 1,
            (false, true) => 2,
            (false, false) => 3,
        };
        let a = self.desc.axle(i);
        out[i] = (moment / (a.track * 0.5) * a.radius).min(self.desc.brakes.torque * 0.3);
        out
    }
}

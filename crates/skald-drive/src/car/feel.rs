use super::{Car, WheelOut, wheel::Roll};
use crate::{
    Force,
    desc::CarDesc,
    smooth,
    surface::{Surface, Surfaces},
    tyre::{Patch, Tyre},
};
use glam::Vec2;

const LAG: f32 = 0.012;
const FASTEST: f32 = 12.0;
const FULL: f32 = 0.8;
const OFFSET: f32 = 0.05;
const HZ: [f32; 2] = [8.0, 60.0];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Feel {
    now: Force,
    hit: f32,
    jolt: f32,
}
impl Feel {
    pub(super) fn rest(&mut self) {
        (self.now.torque, self.now.shake) = (0.0, 0.0);
        (self.hit, self.jolt) = (0.0, 0.0);
    }
}

fn ease(dt: f32, lag: f32) -> f32 {
    1.0 - (-dt / lag).exp()
}
fn soft(x: f32) -> f32 {
    let x = x.clamp(-9.0, 9.0);
    x / (1.0 + x.powi(4)).sqrt().sqrt()
}
fn blow(speed: f32) -> f32 {
    smooth(0.5, 7.0, speed)
}
fn arm(d: &CarDesc) -> f32 {
    d.front.radius * d.steering.caster.to_radians().tan()
}
pub(super) fn most(d: &CarDesc, tyre: &Tyre, load: f32) -> f32 {
    let road = Surface::default();
    let p = Patch { load, surface: &road, wet: 0.0, camber: 0.0, speed: 20.0, extra: 1.0 };
    let (arm, best) = (arm(d), tyre.best(&road).y);
    let at = |k: u32| {
        let f = tyre.force(Vec2::new(0.0, best * k as f32 * 0.05), &p);
        2.0 * (f.f.y * arm - f.align * d.steering.force.trail)
    };
    (1..60).map(at).fold(d.mass * 0.02, f32::max)
}

impl Car {
    pub fn force(&self) -> Force {
        self.feel.now
    }
    pub fn struck(&mut self, speed: f32) {
        self.feel.hit = self.feel.hit.max(blow(speed));
    }
    pub fn lock_turn(&self) -> f32 {
        self.desc.steering.turns * 180.0
    }
    pub fn hold_wheel(&mut self, degrees: f32, range: Option<f32>) {
        let stop = range.filter(|r| *r > 1.0).map_or(f32::MAX, |r| r * 0.5);
        let steer = degrees / self.lock_turn().min(stop);
        self.pedals.steer = if steer.is_finite() { steer.clamp(-1.0, 1.0) } else { 0.0 };
        self.pedals.direct = true;
    }
    fn pull(&self, rolls: &[Roll; 4]) -> f32 {
        let (d, share) = (&self.desc, &self.desc.steering.force);
        let speed = self.s.vel.length();
        if !self.on_wheels() {
            let back = -0.4 * self.pedals.steer.clamp(-1.0, 1.0) * smooth(1.0, 12.0, speed);
            return soft(back * share.strength);
        }
        let (arm, beside) = (arm(d), d.steering.scrub + OFFSET * d.front.radius);
        let one = |(r, side): (&Roll, f32)| {
            if r.touch.is_none() {
                return 0.0;
            }
            let way = r.flow.x.clamp(-1.0, 1.0);
            r.align * way * share.trail - r.f.y * arm - side * beside * r.f.x * share.pull
        };
        let sum: f32 = rolls.iter().zip([-1.0, 1.0]).map(one).sum();
        soft(sum / self.fixed.twist * FULL * share.strength * smooth(0.4, 3.0, speed))
    }
    pub(super) fn hands(&mut self, rolls: &[Roll; 4], h: f32) {
        let want = self.pull(rolls);
        let now = &mut self.feel.now.torque;
        *now += ((want - *now) * ease(h, LAG)).clamp(-FASTEST * h, FASTEST * h);
    }
    pub(super) fn tell(&mut self, all: &Surfaces, dt: f32) {
        let share = self.desc.steering.force;
        let (speed, ahead) = (self.s.vel.length(), self.speed());
        let [left, right] = [self.out.wheels[0], self.out.wheels[1]];
        let down = [left, right].iter().filter(|o| o.touching).count() as f32 * 0.5;
        let damper = 0.55 * (1.0 - smooth(0.5, 7.0, speed)) + 0.12 + 0.08 * smooth(20.0, 70.0, speed);
        let damper = (damper * (0.3 + 0.7 * down) * share.damper).min(1.0);
        let ground = |o: &WheelOut| {
            if !o.touching {
                return [0.0, HZ[0]];
            }
            let s = all.get(o.surface);
            let [much, gap] = s.shakes();
            let k = if s.loose > 0.0 { share.loose } else { share.kerb };
            [0.7 * k * much * smooth(1.0, 10.0, speed), (speed / gap).clamp(HZ[0], HZ[1])]
        };
        let stuck = |i: usize| {
            let rolled = self.s.wheels[i].spin * self.desc.front.radius / ahead;
            smooth(0.6, 0.95, 1.0 - rolled)
        };
        let locked =
            if ahead.abs() > 2.0 && down > 0.0 { stuck(0).max(stuck(1)) * smooth(2.0, 8.0, ahead.abs()) } else { 0.0 };
        let limiter = if self.out.cut { 1.0 } else { 0.0 };
        let mut f = self.feel;
        f.jolt = (f.jolt * (-dt / 0.06).exp()).max(smooth(0.7, 3.5, left.kick.max(right.kick)));
        f.hit = (f.hit * (-dt / 0.15).exp()).max(blow(self.out.hit));
        let parts = [
            ground(&left),
            ground(&right),
            [0.35 * share.bumps * f.jolt, 16.0],
            [0.3 * share.locked * locked, 20.0],
            [0.1 * share.limiter * limiter, 30.0],
            [0.8 * share.hit * f.hit, 12.0],
        ];
        let power: f32 = parts.iter().map(|[a, _]| a * a).sum();
        let pitch: f32 = parts.iter().map(|[a, hz]| a * a * hz).sum();
        let n = &mut f.now;
        n.damper += (damper - n.damper) * ease(dt, 0.05);
        n.shake += (power.sqrt().min(1.0) - n.shake) * ease(dt, 0.025);
        if power > 1e-6 {
            let hz = pitch / power;
            n.shake_hz += (hz - n.shake_hz) * if n.shake_hz > 0.0 { ease(dt, 0.05) } else { 1.0 };
        }
        self.feel = if f.now == f.now.safe() { f } else { Feel::default() };
    }
}

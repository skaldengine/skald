use super::Vehicle;
use crate::world::World;
use glam::{DVec3, Quat, Vec3};
use skald_drive::Pedals;

const SETTLE: u32 = 60;
const LOOK_AGAIN: u32 = 31;
const STILL: f32 = 0.03;
const WHEEL_STILL: f32 = 0.2;
const NUDGE: f64 = 5e-4;

#[derive(Clone, Default)]
pub(super) struct Rest {
    calm: u32,
    turn: u32,
    pedals: Pedals,
    at: (DVec3, Quat),
}

fn turn_at(p: DVec3) -> u32 {
    let mix = |k: u64, x: f64| {
        let k = (k ^ x.to_bits()).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        k ^ (k >> 32)
    };
    (mix(mix(0, p.x), p.z) % LOOK_AGAIN as u64) as u32
}
impl World {
    pub(super) fn stands(&self, id: u32, pos: Vec3, rot: Quat, seen: bool) -> bool {
        self.get(id).is_none_or(|e| (e.pos, e.rot, e.visible) == (pos, rot, e.appears(seen)))
    }
}
impl Vehicle {
    pub(super) fn rests(&mut self, w: &World) -> bool {
        self.rest.calm = if self.is_calm(w) { self.rest.calm.saturating_add(1) } else { 0 };
        if self.rest.calm == 1 {
            self.rest.turn = turn_at(self.car.s.pos);
        }
        self.rest.pedals = self.car.pedals;
        self.rest.at = (self.car.s.pos, self.car.s.rot);
        self.rest.calm > SETTLE && !self.rest.calm.wrapping_add(self.rest.turn).is_multiple_of(LOOK_AGAIN)
    }

    pub(super) fn wake(&mut self) {
        self.rest.calm = 0;
    }
    pub(super) fn is_waiting(&self) -> bool {
        self.rest.calm > SETTLE
    }

    fn is_calm(&self, w: &World) -> bool {
        let (s, out) = (&self.car.s, &self.car.out);
        let alone = self.driver.is_none() && self.ahead.is_none() && self.ghost <= 0.0;
        let stands = s.vel.length() < STILL && s.spin.length() < STILL && s.air <= 0.0 && s.shift <= 0.0;
        let turns = |k: usize| s.wheels[k].spin.abs() > WHEEL_STILL || s.wheels[k].leak > 0.0 && s.wheels[k].flat < 1.0;
        let left_alone = self.car.pedals == self.rest.pedals
            && self.car.pedals.throttle <= 0.0
            && s.pos.distance(self.rest.at.0) < NUDGE
            && s.rot.dot(self.rest.at.1).abs() > 0.999_999;
        let carried = out.wheels.iter().filter(|o| o.touching && o.who > 0);
        alone
            && stands
            && left_alone
            && !(0..4).any(turns)
            && out.wheels.iter().any(|o| o.touching)
            && carried.clone().all(|o| w.phys.is_there(o.who) && w.phys.speed_of(o.who, o.at).length() < STILL)
    }

    pub(super) fn wait(&mut self, dt: f32) {
        self.car.wait(dt);
        self.car.s.vel = Vec3::ZERO;
        self.car.s.spin = Vec3::ZERO;
        self.car.s.wheels.iter_mut().for_each(|r| r.spin = 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cars_in_a_full_car_park_look_in_different_frames() {
        for gap in [2.6, 4.0, 8.0] {
            let mut looks = [0; LOOK_AGAIN as usize];
            for k in 0..320 {
                let at = DVec3::new((k % 16) as f64 * gap, 0.3, (k / 16) as f64 * 8.0);
                looks[turn_at(at) as usize] += 1;
            }
            assert!(looks.iter().all(|n| (1..=30).contains(n)), "{gap} m apart: {looks:?}");
        }
    }
}

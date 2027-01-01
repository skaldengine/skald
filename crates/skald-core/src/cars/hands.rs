use super::{Garage, Vehicle};
use crate::{input::PLAYERS, world::World};

const SAME: f32 = 1e-4;
const SAME_DEGREES: f32 = 0.06;
const SURE: u8 = 2;

#[derive(Clone, Copy, Debug)]
pub struct Rim {
    pub steer: f32,
    pub turn: Option<[f32; 2]>,
    pub own: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub player: Option<usize>,
    follows: Option<bool>,
    steps: u8,
}
impl Hands {
    fn hear(&mut self, rims: &[Rim], same: impl Fn(&Rim) -> bool, telling: bool) {
        let own = rims.iter().any(|r| r.own && same(r));
        self.follows = own.then(|| telling && !rims.iter().any(|r| !r.own && same(r)));
    }
    fn step(&mut self, free: bool) {
        self.steps = match self.follows.take().filter(|_| free) {
            Some(true) => (self.steps + 1).min(SURE),
            Some(false) => self.steps,
            None => 0,
        };
    }
    fn holds(&self) -> bool {
        self.steps >= SURE
    }
}
impl Vehicle {
    pub(crate) fn steer(&mut self, x: f32, rims: &[Rim]) {
        let x = if x.is_finite() { x.clamp(-1.0, 1.0) } else { 0.0 };
        let same = |r: &Rim| (r.steer - x).abs() < SAME;
        let rim = rims.iter().find(|r| same(r));
        (self.car.pedals.steer, self.car.pedals.direct) = (x, rim.is_some());
        if let Some([degrees, range]) = rim.and_then(|r| r.turn) {
            self.car.hold_wheel(degrees, Some(range));
        }
        self.hands.hear(rims, same, (SAME..1.0 - SAME).contains(&x.abs()));
    }
    pub(crate) fn hold_wheel(&mut self, degrees: f32, rims: &[Rim]) {
        self.car.hold_wheel(degrees, None);
        let same = |r: &Rim| r.turn.is_some_and(|t| (t[0] - degrees).abs() < SAME_DEGREES);
        self.hands.hear(rims, same, degrees.abs() > SAME_DEGREES);
    }
}
impl Garage {
    pub(super) fn hands(&mut self, w: &mut World) {
        for v in self.cars.values_mut() {
            v.hands.step(!v.led && v.driver.is_none());
        }
        let held = || self.cars.values().filter(|v| v.hands.holds());
        let far = |v: &&Vehicle| {
            let at = v.car.origin();
            at.distance_squared(w.eye_near(at))
        };
        let found = held().filter(|v| v.hands.player.is_none());
        let near = found.min_by(|a, b| far(a).total_cmp(&far(b))).map(|v| v.car.force());
        if near.is_some() {
            w.desk.force[0] = near;
        }
        for v in held() {
            if let Some(p) = v.hands.player.filter(|p| *p < PLAYERS) {
                w.desk.force[p] = Some(v.car.force());
            }
        }
    }
}

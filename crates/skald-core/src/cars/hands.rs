use super::{Garage, Vehicle};
use crate::{input::PLAYERS, world::World};

const HELD: f32 = 0.5;
const SAME: f32 = 1e-4;

#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub player: Option<usize>,
    held: f32,
}
impl Vehicle {
    pub(crate) fn steer(&mut self, x: f32, wheel: Option<f32>, turn: Option<[f32; 2]>) {
        let p = &mut self.car.pedals;
        p.steer = if x.is_finite() { x.clamp(-1.0, 1.0) } else { 0.0 };
        p.direct = wheel.is_some_and(|w| (w - p.steer).abs() < SAME);
        if let Some([degrees, range]) = turn.filter(|_| p.direct) {
            self.car.hold_wheel(degrees, Some(range));
        }
        if wheel.is_some() {
            self.hands.held = HELD;
        }
    }
    pub(crate) fn hold_wheel(&mut self, degrees: f32) {
        self.car.hold_wheel(degrees, None);
        self.hands.held = HELD;
    }
}
impl Garage {
    pub(super) fn hands(&mut self, w: &mut World) {
        let free = |v: &&Vehicle| !v.led && v.driver.is_none();
        let far = |v: &&Vehicle| {
            let at = v.car.origin();
            at.distance_squared(w.eye_near(at))
        };
        let asks = |v: &&Vehicle| v.hands.player.is_none() && v.hands.held > 0.0;
        let order =
            |a: &&Vehicle, b: &&Vehicle| b.car.pedals.direct.cmp(&a.car.pedals.direct).then(far(a).total_cmp(&far(b)));
        let near = self.cars.values().filter(free).filter(asks).min_by(order).map(|v| v.car.force());
        if near.is_some() {
            w.desk.force[0] = near;
        }
        for v in self.cars.values_mut() {
            v.hands.held = (v.hands.held - w.dt).max(0.0);
            if let Some(p) = v.hands.player.filter(|p| *p < PLAYERS && free(&&*v)) {
                w.desk.force[p] = Some(v.car.force());
            }
        }
    }
}

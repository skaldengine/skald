//! Rettung: Ein Zustand, der keine Zahlen mehr enthält oder davonfliegt, würde das Spiel anhalten. Das Auto steht dann
//! wieder dort, wo es zuletzt heil war.
use super::{Car, State, Wheel};
use crate::tyre::Heat;
use glam::Vec3;

/// Schneller ist nichts, was noch stimmt, m/s und rad/s
const WILD: f32 = 1.0e4;

/// Eine Summe ist nur dann eine Zahl, wenn es alle ihre Teile sind
fn sum(w: &Wheel) -> f32 {
    let Heat { skin, core, wear } = w.heat;
    w.travel + w.rate + w.spin + w.turn + w.bend.x + w.bend.y + skin + core + wear + w.abs + w.steer + w.flat + w.leak
}
fn sound(s: &State) -> bool {
    let body = s.rot.length_squared() + s.engine + s.boost + s.shift + s.since + s.hold + s.push + s.steer;
    let rest = s.traction + s.air + s.fuel + s.lean + s.body.element_sum() + s.wheels.iter().map(sum).sum::<f32>();
    let slow = |v: Vec3| v.abs().max_element() < WILD;
    // Der Vergleich mit NaN ist immer falsch, `max_element` übergeht es aber
    s.pos.is_finite() && (body + rest).is_finite() && s.vel.is_finite() && s.spin.is_finite() && slow(s.vel + s.spin)
}
impl Car {
    /// Stimmt etwas nicht mehr, steht es danach still am letzten heilen Ort. Zurück kommt, ob das nötig war
    pub fn mend(&mut self) -> bool {
        if sound(&self.s) {
            self.safe = (self.origin(), self.s.rot);
            return false;
        }
        let (pos, rot) = self.safe;
        for i in 0..4 {
            let w = &mut self.s.wheels[i];
            (w.turn, w.abs) = (0.0, 1.0);
            if !(w.heat.skin + w.heat.core + w.heat.wear + w.flat + w.leak).is_finite() {
                self.fresh(i);
            }
        }
        let s = &mut self.s;
        (s.boost, s.since, s.push, s.traction) = (0.0, 1.0, 0.0, 1.0);
        if !s.fuel.is_finite() {
            s.fuel = self.desc.tank;
        }
        self.grip = [0.0; 4];
        self.place(pos, rot, 0.0);
        self.out.begin();
        self.out.mended = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::{Air, Car, CarDesc, Pedals, Surfaces, surface::Flat};
    use glam::{Quat, Vec3};
    use std::sync::Arc;

    #[test]
    fn a_broken_state_does_not_stop_the_game() {
        let (all, ground) = (Surfaces::default(), Flat { surface: 0, wet: 0.0 });
        type Break = fn(&mut Car);
        let ways: [Break; 7] = [
            |c| c.s.pos.x = f64::NAN,
            |c| c.s.vel.y = f32::INFINITY,
            |c| c.s.spin.z = f32::NAN,
            |c| c.s.wheels[2].spin = f32::NAN,
            |c| c.s.wheels[1].heat.skin = f32::NAN,
            |c| c.s.engine = f32::NAN,
            |c| c.s.vel = Vec3::splat(1e9),
        ];
        for (k, spoil) in ways.iter().enumerate() {
            for name in ["gt", "bike"] {
                let (d, t) = CarDesc::preset(name).unwrap();
                let mut c = Car::new(Arc::new(d), &t, Vec3::ZERO, Quat::IDENTITY);
                c.pedals = Pedals { throttle: 0.5, ..Default::default() };
                let go = |c: &mut Car, n: usize| {
                    (0..n).for_each(|_| c.step(1.0 / 60.0, &ground, &all, &Air::default()));
                };
                go(&mut c, 60);
                let was = c.origin();
                spoil(&mut c);
                go(&mut c, 1);
                assert!(c.origin().distance(was) < 0.5, "{name}, {k}: {} instead of {was}", c.origin());
                go(&mut c, 120);
                assert!(c.origin().is_finite() && c.speed() > 2.0, "{name}, {k}: {} m/s", c.speed());
            }
        }
    }
    #[test]
    fn a_storm_without_a_number_is_survived() {
        let (all, ground) = (Surfaces::default(), Flat { surface: 0, wet: 0.0 });
        let (d, t) = CarDesc::preset("gt").unwrap();
        let mut c = Car::new(Arc::new(d), &t, Vec3::new(3.0, 0.0, 4.0), Quat::IDENTITY);
        c.step(1.0 / 60.0, &ground, &all, &Air { wind: Vec3::splat(f32::NAN), draft: 0.0 });
        assert!(c.origin().distance(Vec3::new(3.0, 0.0, 4.0)) < 0.1 && c.out.mended, "{}", c.origin());
    }
}

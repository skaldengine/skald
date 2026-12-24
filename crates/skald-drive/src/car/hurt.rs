//! Schäden, die man spürt: weniger Kraft, mehr Luftwiderstand, weniger Abtrieb und eine Lenkung, die zieht. Wer sie will,
//! setzt [`Car::hurt`](super::Car::hurt), sonst fährt ein zerbeultes Auto wie ein neues.
use super::Car;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hurt {
    /// So viel fehlt vom Moment des Motors, 0 bis 1
    pub power: f32,
    /// So viel mehr Luftwiderstand, 0.3 = drei Zehntel mehr
    pub drag: f32,
    /// So viel fehlt vom Abtrieb vorn und hinten, 0 bis 1
    pub down: [f32; 2],
    /// Verbogene Spurstange: So weit zeigen die Vorderräder nach rechts, Bogenmaß
    pub pull: f32,
}
impl Hurt {
    /// Anteil der Kurventempi, den ein Fahrer sich noch zutraut
    pub fn trust(&self) -> f32 {
        1.0 - 0.06 * (self.down[0] + self.down[1]) - (self.pull.abs() * 2.0).min(0.1)
    }
}
impl Car {
    /// Einschlag, den die verbogene Achse dazugibt. Fahrer des Rechners halten fast ganz dagegen
    pub(super) fn bent(&self) -> f32 {
        self.hurt.pull * if self.pedals.pilot { 0.2 } else { 1.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Air, CarDesc, Pedals, Surfaces, surface::Flat};
    use glam::{Quat, Vec3};
    use std::sync::Arc;

    fn drive(hurt: Hurt) -> Car {
        let (d, t) = CarDesc::preset("gt").unwrap();
        let mut c = Car::new(Arc::new(d), &t, Vec3::ZERO, Quat::IDENTITY);
        c.hurt = hurt;
        c.pedals = Pedals { throttle: 1.0, ..Default::default() };
        let (all, ground) = (Surfaces::default(), Flat { surface: 0, wet: 0.0 });
        for _ in 0..480 {
            c.step(1.0 / 60.0, &ground, &all, &Air::default());
        }
        c
    }
    #[test]
    fn a_wreck_is_slow_and_pulls_to_one_side() {
        let good = drive(Hurt::default());
        let weak = drive(Hurt { power: 0.4, drag: 0.5, ..Default::default() });
        assert!(weak.speed() < good.speed() - 6.0, "{} {}", weak.speed(), good.speed());
        let bent = drive(Hurt { pull: 0.01, ..Default::default() });
        assert!(good.origin().x.abs() < 1.0 && bent.origin().x > good.origin().x + 3.0, "{:?}", bent.origin());
    }
}

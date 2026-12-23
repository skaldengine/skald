//! Was sich verbraucht und an der Box ersetzt wird: Reifen und Benzin.
use super::Car;
use crate::{
    G,
    desc::TyreDesc,
    tyre::{Heat, Tyre},
};

/// Heizwert von Benzin in J je Liter, und wie viel davon am Rad ankommt
const PETROL: f32 = 32.0e6;
const USED: f32 = 0.31;
/// Liter je Sekunde und Liter Hubraum etwa, die er auch im Stand braucht
const IDLE: f32 = 0.0003;
/// So viel Luft verliert je Sekunde ein Reifen, der bis auf das Gewebe abgefahren ist
const TORN: f32 = 0.6;

impl Car {
    /// Rad `i` bekommt einen neuen Reifen derselben Sorte
    pub(super) fn fresh(&mut self, i: usize) {
        let w = &mut self.s.wheels[i];
        (w.heat, w.flat, w.leak) = (Heat::warm(&self.tyres[i / 2].desc), 0.0, 0.0);
    }
    /// Andere Reifen auf die Achse `a`, 0 vorn, 1 hinten
    pub fn fit(&mut self, a: usize, tyre: &TyreDesc) {
        let axle = if a == 0 { &self.desc.front } else { &self.desc.rear };
        let load = self.fixed.rest[a] + axle.wheel_mass * G;
        self.fixed.free[a] = axle.radius + load / (tyre.spring * 1000.0);
        self.tyres[a] = Tyre::new(tyre, axle.radius, self.desc.mass * 0.25 * G);
        self.fresh(a * 2);
        self.fresh(a * 2 + 1);
    }
    /// Luft entweicht: nach `seconds` ist der Reifen platt
    pub fn puncture(&mut self, i: usize, seconds: f32) {
        self.s.wheels[i].leak = 1.0 / seconds.max(0.05);
    }
    /// Haftung aller Reifen im Mittel, 1 = neu und warm. Danach richtet sich, wie schnell ein Fahrer Kurven nimmt
    pub fn condition(&self) -> f32 {
        let one = |i: usize| self.s.wheels[i].heat.grip(&self.tyres[i / 2].desc) * self.pressed(i);
        (0..4).map(one).sum::<f32>() * 0.25
    }
    /// Anteil der Haftung, den die Luft im Reifen übrig lässt
    pub(super) fn pressed(&self, i: usize) -> f32 {
        1.0 - 0.45 * self.s.wheels[i].flat
    }
    /// Halbmesser ohne Last: Platt sitzt die Felge tiefer
    pub(super) fn free(&self, i: usize) -> f32 {
        self.fixed.free[i / 2] * (1.0 - 0.11 * self.s.wheels[i].flat)
    }
    pub(super) fn leak(&mut self, i: usize, h: f32) {
        let w = &mut self.s.wheels[i];
        if w.heat.wear >= 1.0 && w.leak <= 0.0 {
            w.leak = TORN;
        }
        w.flat = (w.flat + w.leak * h).min(1.0);
    }
    /// Kommt noch Benzin?
    pub(super) fn fed(&self) -> bool {
        self.desc.tank <= 0.0 || self.s.fuel > 0.0 || self.desc.engine.electric
    }
    /// `power`: was der Motor gerade leistet, W
    pub(super) fn burn(&mut self, power: f32, h: f32) {
        if self.desc.tank > 0.0 && self.s.fuel > 0.0 {
            let flow = power.max(0.0) / (PETROL * USED) + IDLE;
            self.s.fuel = (self.s.fuel - flow * self.thirst * h).max(0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Air, Car, CarDesc, Pedals, Surfaces, desc::TyreDesc, surface::Flat};
    use glam::{Quat, Vec3};
    use std::sync::Arc;

    fn car(tank: f32) -> Car {
        let (mut d, t) = CarDesc::preset("gt").unwrap();
        d.tank = tank;
        Car::new(Arc::new(d), &t, Vec3::ZERO, Quat::IDENTITY)
    }
    fn run(c: &mut Car, seconds: f32) {
        let (all, ground) = (Surfaces::default(), Flat { surface: 0, wet: 0.0 });
        for _ in 0..(seconds * 60.0) as usize {
            c.step(1.0 / 60.0, &ground, &all, &Air::default());
        }
    }
    #[test]
    fn an_empty_tank_stops_the_engine() {
        let (mut full, mut none) = (car(50.0), car(50.0));
        none.s.fuel = 0.0;
        for c in [&mut full, &mut none] {
            c.pedals = Pedals { throttle: 1.0, ..Default::default() };
            run(c, 5.0);
        }
        assert!(full.speed() > 25.0 && none.speed() < 1.0, "{} {}", full.speed(), none.speed());
        assert!(full.s.fuel < 50.0 && full.s.fuel > 49.0, "{}", full.s.fuel);
    }
    #[test]
    fn a_flat_tyre_sinks_and_holds_less() {
        let mut c = car(0.0);
        run(&mut c, 1.0);
        let (high, good) = (c.wheel_pose(1, false).0.y, c.condition());
        c.puncture(1, 0.5);
        run(&mut c, 2.0);
        assert!(c.s.wheels[1].flat > 0.99 && c.wheel_pose(1, false).0.y < high - 0.02);
        assert!(c.condition() < good - 0.05);
        c.renew();
        assert!(c.s.wheels[1].flat == 0.0 && c.condition() > good - 0.02);
    }
    #[test]
    fn rain_tyres_hold_in_the_rain() {
        let brake = |name: &str| {
            let mut c = car(0.0);
            let t = TyreDesc::find(name, &|_| None).unwrap();
            (0..2).for_each(|a| c.fit(a, &t));
            c.place(Vec3::ZERO, Quat::IDENTITY, 40.0);
            c.pedals = Pedals { brake: 1.0, ..Default::default() };
            let (all, ground) = (Surfaces::default(), Flat { surface: 0, wet: 1.0 });
            (0..60).for_each(|_| c.step(1.0 / 60.0, &ground, &all, &Air::default()));
            c.speed()
        };
        assert!(brake("rain") < brake("slick") - 2.0);
    }
}

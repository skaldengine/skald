//! Aus der Beschreibung werden feste Werte: beim Bauen und noch einmal, wenn die Werkstatt ein Teil gewechselt hat.
use super::{Car, Fixed, gears};
use crate::{
    G,
    desc::{CarDesc, TyreDesc},
    tyre::Tyre,
};
use std::sync::Arc;

pub(super) fn fixed(desc: &CarDesc, tyres: &[TyreDesc; 2]) -> (Fixed, [Tyre; 2]) {
    let mid = desc.middle();
    let axles = [&desc.front, &desc.rear];
    let share = [desc.balance, 1.0 - desc.balance];
    let sprung = (desc.mass - 2.0 * (axles[0].wheel_mass + axles[1].wheel_mass)).max(desc.mass * 0.4);
    // So verteilt, dass der Wagenkasten ohne Nicken steht
    let rest = share.map(|s| sprung * s * 0.5 * G);
    let load = [0, 1].map(|a| rest[a] + axles[a].wheel_mass * G);
    let normal = desc.mass * 0.25 * G;
    let damp = [0, 1].map(|a| {
        let c = 2.0 * (axles[a].spring * 1000.0 * rest[a] / G).sqrt();
        axles[a].damping.map(|d| c * d)
    });
    let fixed = Fixed {
        inertia: desc.turning(),
        sprung,
        hub: [0, 1, 2, 3].map(|i| desc.hub(i) - mid),
        rest,
        free: [0, 1].map(|a| axles[a].radius + load[a] / (tyres[a].spring * 1000.0)),
        damp,
        // Reifen und Felge: viel Masse außen. Ein Drittel gehört zur Aufhängung und dreht sich nicht
        wheel_inertia: [0, 1].map(|a| 0.62 * 0.8 * axles[a].wheel_mass * axles[a].radius.powi(2)),
        up: gears::points(desc),
        tyre_size: [0, 1].map(|a| (axles[a].width * axles[a].radius / 0.08).clamp(0.1, 8.0)),
        peak: desc.engine.peak(),
    };
    (fixed, [0, 1].map(|a| Tyre::new(&tyres[a], axles[a].radius, normal)))
}
impl Car {
    /// Umgebaut, wo es gerade steht. `tyres` sind die, die jetzt darauf sind: Wer neue will, ruft danach
    /// [`Car::fit`]. Der Tank bleibt so voll, wie er war
    pub fn rebuild(&mut self, desc: Arc<CarDesc>, tyres: &[TyreDesc; 2]) {
        let (origin, rot) = (self.origin(), self.s.rot);
        let full = if self.desc.tank > 0.0 { self.s.fuel / self.desc.tank } else { 1.0 };
        (self.fixed, self.tyres) = fixed(&desc, tyres);
        self.desc = desc;
        let top = self.desc.gearbox.gears.len() as i32;
        (self.s.gear, self.s.next, self.s.shift) = (self.s.gear.min(top), self.s.next.min(top), 0.0);
        self.s.fuel = full * self.desc.tank;
        self.s.boost = if self.desc.engine.turbo.is_some() { self.s.boost } else { 0.0 };
        // Der Schwerpunkt liegt jetzt vielleicht woanders im Auto
        self.shift_to(origin, rot);
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Air, Car, CarDesc, Pedals, Surfaces,
        desc::{Tune, TyreDesc},
        surface::Flat,
    };
    use glam::{Quat, Vec3};
    use std::sync::Arc;

    fn tuned(text: &str) -> (Arc<CarDesc>, [TyreDesc; 2]) {
        let (d, _) = CarDesc::preset("gt").unwrap();
        let (d, t) = d.tuned(&[toml::from_str::<Tune>(text).unwrap()], &|_| None).unwrap();
        (Arc::new(d), t)
    }
    fn stock() -> Car {
        let (d, t) = tuned("");
        Car::new(d, &t, Vec3::new(5.0, 0.0, 2.0), Quat::from_rotation_y(0.4))
    }
    fn run(c: &mut Car, throttle: f32, seconds: f32) {
        let (all, ground) = (Surfaces::default(), Flat { surface: 0, wet: 0.0 });
        c.pedals = Pedals { throttle, ..Default::default() };
        for _ in 0..(seconds * 60.0) as usize {
            c.step(1.0 / 60.0, &ground, &all, &Air::default());
        }
    }
    #[test]
    fn a_rebuilt_car_is_the_same_as_one_built_so() {
        let (d, t) = tuned("scale = { mass = 0.8, 'engine.torque' = 1.3 }\nadd = { balance = 0.05 }");
        let mut new = Car::new(d.clone(), &t, Vec3::new(5.0, 0.0, 2.0), Quat::from_rotation_y(0.4));
        let mut old = stock();
        old.rebuild(d, &t);
        assert!(old.origin().distance(new.origin()) < 1e-4);
        [&mut new, &mut old].into_iter().for_each(|c| run(c, 1.0, 3.0));
        assert!((new.speed() - old.speed()).abs() < 0.01, "{} {}", new.speed(), old.speed());
        // Am Anfang begrenzen die Reifen, und mit mehr Last vorn sogar früher. Danach zählt die Kraft
        let mut stock = stock();
        run(&mut stock, 1.0, 9.0);
        run(&mut new, 1.0, 6.0);
        assert!(new.speed() > stock.speed() + 0.5, "{} {}", new.speed(), stock.speed());
    }
    #[test]
    fn it_goes_on_driving_where_it_was() {
        let mut c = stock();
        run(&mut c, 1.0, 4.0);
        let (at, speed) = (c.origin(), c.speed());
        let (d, t) = tuned("add = { balance = 0.08, centre = 0.03 }\nset = { 'gearbox.gears' = [3.0, 2.0] }");
        c.rebuild(d, &t);
        assert!(c.origin().distance(at) < 1e-3 && (c.speed() - speed).abs() < 1e-3 && c.s.gear <= 2);
        run(&mut c, 0.3, 1.0);
        assert!(c.s.pos.is_finite() && !c.out.mended && c.origin().y.abs() < 0.1, "{:?}", c.origin());
    }
}

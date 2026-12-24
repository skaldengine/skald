//! Fahren auf Ketten: Beide Rollen einer Seite drehen gleich schnell, gelenkt wird mit dem Unterschied zwischen links und
//! rechts. So wendet es auch auf der Stelle, und die Ketten radieren dabei quer über den Boden.
use super::{Car, drive::lock, wheel::Roll};
use crate::{G, desc::LockDesc};

const SIDES: [[usize; 2]; 2] = [[0, 2], [1, 3]];
/// Mit einer Kette verbunden
const TIED: LockDesc = LockDesc { power: 0.0, coast: 0.0, preload: 1.0e12 };
/// So viel Querbeschleunigung mutet die Lenkung ihm zu, g
const SIDEWAYS: f32 = 0.45;
/// So schnell folgen die Hebel dem Wunsch, ganze Ausschläge je Sekunde
const QUICK: f32 = 3.0;

impl Car {
    /// Schneller dreht es sich bei diesem Tempo nicht, rad/s
    fn quickest(&self, speed: f32) -> f32 {
        let turn = self.desc.belts.as_ref().map_or(0.0, |b| b.turn.to_radians());
        turn.min(G * SIDEWAYS / speed.abs().max(0.1))
    }
    /// Lenkung für diesen Bogen, wie [`Car::ask`]
    pub(super) fn ask_belts(&self, bend: f32) -> f32 {
        // Aus dem Stand soll es schon wissen, wohin
        let v = self.speed().abs().max(2.0);
        (v * bend / self.quickest(v).max(1e-3)).clamp(-1.0, 1.0)
    }
    /// Es dreht sich auf der Stelle: keiner gibt Gas oder bremst
    pub(super) fn pivots(&self) -> bool {
        let p = &self.pedals;
        self.desc.belts.is_some()
            && p.steer.abs() > 0.05
            && p.throttle.max(p.brake).max(p.hand) < 0.02
            && self.s.vel.length() < 1.0
    }
    pub(super) fn levers(&mut self, h: f32) {
        let end = self.desc.steering.lock.to_radians();
        let most = end * QUICK * h;
        self.s.steer += (self.pedals.steer.clamp(-1.0, 1.0) * end - self.s.steer).clamp(-most, most);
        self.s.wheels.iter_mut().for_each(|w| w.steer = 0.0);
    }
    /// Was zusammenhängt, dreht gleich schnell
    pub(super) fn tie(&self, spin: &mut [f32; 4], ease: &[f32; 4]) {
        SIDES.iter().for_each(|s| lock(spin, ease, s, &[], &TIED, 0.0));
    }
    /// Die eine Kette schneller, die andere langsamer, bis es sich so dreht, wie gelenkt wird
    pub(super) fn twist(&self, spin: &mut [f32; 4], ease: &[f32; 4], rolls: &[Roll; 4]) {
        let Some(b) = self.desc.belts.as_ref().filter(|_| self.fed() && self.pedals.hand <= 0.5) else { return };
        let v = self.speed();
        // Rückwärts dreht es wie ein Auto, das rückwärts einschlägt
        let way = if self.s.gear < 0 && v < -0.3 { -1.0 } else { 1.0 };
        let most = self.quickest(v);
        let want = self.s.steer / self.desc.steering.lock.to_radians() * most * way;
        let real = -(self.s.rot.inverse() * self.s.spin).y;
        // Ketten rutschen beim Drehen immer: Der Unterschied muss größer sein, als die Drehung allein verlangt
        let goal = (want + 3.0 * (want - real)).clamp(-4.0 * most, 4.0 * most);
        let r = rolls.iter().map(|r| r.radius).sum::<f32>() * 0.25;
        let mean = SIDES.map(|[i, j]| (spin[i] + spin[j]) * 0.5);
        let give = ease.iter().sum::<f32>() * 0.25;
        let limit = b.force * 1000.0 * r;
        let t = ((goal * self.desc.front.track / r - (mean[0] - mean[1])) / give).clamp(-limit, limit);
        for (side, sign) in SIDES.iter().zip([0.5, -0.5]) {
            side.iter().for_each(|i| spin[*i] += t * sign * ease[*i]);
        }
        // Auf der Stelle heißt auf der Stelle, auch am Hang
        if self.pivots() {
            let t = (-(mean[0] + mean[1]) * 0.5 / give).clamp(-limit * 0.5, limit * 0.5);
            (0..4).for_each(|i| spin[i] += t * ease[i]);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Air, Car, CarDesc, Pedals, Surfaces, car::Help, surface::Flat};
    use glam::{Quat, Vec3};
    use std::sync::Arc;

    fn run(kmh: f32, seconds: f32, p: Pedals) -> Car {
        let (d, t) = CarDesc::preset("tank").unwrap();
        let mut c = Car::new(Arc::new(d), &t, Vec3::ZERO, Quat::IDENTITY);
        let (all, flat) = (Surfaces::default(), Flat { surface: 0, wet: 0.0 });
        c.help = Help::level(0.5);
        c.place(Vec3::ZERO, Quat::IDENTITY, kmh / 3.6);
        for _ in 0..(seconds * 60.0) as usize {
            c.pedals = p;
            c.step(1.0 / 60.0, &flat, &all, &Air::default());
        }
        c
    }
    fn turning(c: &Car) -> f32 {
        -c.s.spin.y.to_degrees()
    }
    #[test]
    fn it_turns_on_the_spot() {
        let c = run(0.0, 3.0, Pedals { steer: 1.0, ..Default::default() });
        assert!((20.0..50.0).contains(&turning(&c)), "{} degrees per second", turning(&c));
        assert!(c.origin().length() < 0.6, "it wanders to {}", c.origin());
        assert!(c.s.wheels[0].spin > 0.5 && c.s.wheels[1].spin < -0.5, "the belts run against each other");
        let still = run(0.0, 3.0, Pedals::default());
        assert!(still.origin().with_y(0.0).length() < 0.05 && turning(&still).abs() < 0.1);
        assert!(still.origin().y.abs() < 0.05, "{}", still.origin().y);
    }
    #[test]
    fn both_rollers_of_a_belt_turn_alike() {
        let c = run(20.0, 2.0, Pedals { steer: 0.6, throttle: 0.6, ..Default::default() });
        let w = &c.s.wheels;
        assert!((w[0].spin - w[2].spin).abs() < 0.02 && (w[1].spin - w[3].spin).abs() < 0.02);
        assert!(w[0].spin > w[1].spin + 0.5 && turning(&c) > 6.0, "{}", turning(&c));
        assert!(c.s.wheels.iter().all(|w| w.steer == 0.0));
    }
    #[test]
    fn it_gets_up_to_speed_and_stops() {
        let c = run(0.0, 25.0, Pedals { throttle: 1.0, ..Default::default() });
        assert!((45.0..85.0).contains(&(c.speed() * 3.6)), "{} km/h", c.speed() * 3.6);
        assert!(c.origin().x.abs() < 1.5, "it drifts by {}", c.origin().x);
        let c = run(50.0, 4.0, Pedals { hand: 1.0, ..Default::default() });
        assert!(c.speed().abs() < 0.3, "{}", c.speed());
    }
}

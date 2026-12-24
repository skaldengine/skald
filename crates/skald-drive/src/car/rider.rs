//! Der Fahrer auf einem Motorrad oder Fahrrad ist ein großer Teil des Gewichts und sitzt nicht still: In der Kurve hängt
//! er sich nach innen, beim Bremsen stemmt er sich zurück, über Buckel und im Sprung steht er auf. Zur Seite wirkt das
//! wirklich: Die Maschine braucht dann für denselben Bogen weniger Schräglage.
use super::{Car, body::Push};
use crate::{G, smooth};
use glam::{Quat, Vec3};

/// So schnell folgt der Körper, s: zur Seite, hoch, vor und zurück
const EASE: [f32; 3] = [0.16, 0.12, 0.22];
/// Darunter setzt sich niemand neben die Maschine, darüber ganz, m/s
const SPEED: [f32; 2] = [4.0, 11.0];

impl Car {
    /// Haltung des Fahrers: x zur Seite, rechts positiv, y aufgestanden, z nach hinten. Jede von −1 bis 1
    pub fn rider(&self) -> Vec3 {
        self.s.body
    }
    /// Wohin ihn das gegen seinen Platz verschiebt und dreht, in den Achsen der Maschine
    pub fn saddle(&self) -> (Vec3, Quat) {
        let Some(l) = &self.desc.lean else { return (Vec3::ZERO, Quat::IDENTITY) };
        let b = self.s.body;
        let off = Vec3::new(b.x * l.reach, b.y * 0.16 - b.x.abs() * 0.03, b.z * 0.09);
        // Reicht der Platz zum Hinaushängen, dreht er sich auch mehr hinein
        let roll = (b.x * l.reach * 75.0).to_radians();
        (off, Quat::from_rotation_z(-roll) * Quat::from_rotation_x((b.z * 11.0 - b.y * 7.0).to_radians()))
    }
    /// So viel Schräglage spart ihm sein Gewicht höchstens, Bogenmaß
    pub(super) fn full_hang(&self) -> f32 {
        let far = self.desc.lean.map_or(0.0, |l| l.rider * l.reach);
        (far / self.desc.centre).atan() * smooth(SPEED[0], SPEED[1], self.speed())
    }
    /// Und gerade jetzt, nach rechts positiv
    pub(super) fn hang(&self) -> f32 {
        let far = self.desc.lean.map_or(0.0, |l| l.rider * l.reach * self.s.body.x);
        (far / self.desc.centre).atan()
    }
    /// Er bewegt sich dorthin, wo er jetzt gebraucht wird
    pub(super) fn shift_weight(&mut self, h: f32) {
        let Some(l) = self.desc.lean else { return };
        let v = self.speed();
        let p = &self.pedals;
        let rough = self.s.wheels.iter().fold(0.0f32, |m, w| m.max(w.rate.abs()));
        let side = (self.s.lean / (l.most.to_radians() * 0.8)).clamp(-1.0, 1.0) * smooth(SPEED[0], SPEED[1], v);
        let stand = if self.s.air > 0.05 { 1.0 } else { smooth(0.5, 1.6, rough) * smooth(3.0, 8.0, v) };
        // Wer selbst tritt, steht zum Antreten auf
        let push = if self.desc.engine.muscle() {
            p.throttle * smooth(9.0, 5.0, v) * smooth(0.7, 1.0, p.throttle)
        } else {
            0.0
        };
        let back = p.brake * smooth(2.0, 9.0, v) - p.throttle * smooth(16.0, 42.0, v);
        let want = if self.s.down { Vec3::ZERO } else { Vec3::new(side, stand.max(push), back.clamp(-1.0, 1.0)) };
        let ease = Vec3::from_array(EASE.map(|e| 1.0 - (-h / e).exp()));
        self.s.body += (want - self.s.body) * ease;
    }
    /// Sein Gewicht neben der Mitte zieht die Maschine zu dieser Seite, solange sie steht oder rollt
    pub(super) fn weigh(&self, p: &mut Push, ahead: Vec3) {
        let far = self.desc.lean.map_or(0.0, |l| l.rider * l.reach * self.s.body.x);
        p.t += ahead * (self.desc.mass * G * far * self.slant().cos());
    }
}

#[cfg(test)]
mod tests {
    use crate::{Air, Car, CarDesc, Pedals, Surfaces, car::Help, surface::Flat};
    use glam::{Quat, Vec3};
    use std::sync::Arc;

    fn ride(more: &str, kmh: f32, seconds: f32, p: Pedals) -> Car {
        let (d, t) = CarDesc::parse(more, &|_| None).unwrap();
        let (all, flat) = (Surfaces::default(), Flat { surface: 0, wet: 0.0 });
        let mut c = Car::new(Arc::new(d), &t, Vec3::ZERO, Quat::IDENTITY);
        c.help = Help::level(0.5);
        c.place(Vec3::ZERO, Quat::IDENTITY, kmh / 3.6);
        for _ in 0..(seconds * 60.0) as usize {
            c.pedals = p;
            c.step(1.0 / 60.0, &flat, &all, &Air::default());
        }
        c
    }
    #[test]
    fn who_hangs_off_needs_less_lean_for_the_same_bend() {
        let p = Pedals { steer: 0.6, throttle: 0.25, ..Default::default() };
        let (hangs, sits) =
            (ride("preset = 'bike'", 80.0, 3.0, p), ride("preset = 'bike'\n[lean]\nreach = 0", 80.0, 3.0, p));
        assert!(hangs.rider().x > 0.4 && hangs.saddle().0.x > 0.05, "{}", hangs.rider());
        assert!(!hangs.s.down && !sits.s.down);
        // Bogen je Schräglage: Mit dem Gewicht innen kommt mehr Bogen heraus
        let turn = |c: &Car| -c.s.spin.y * c.speed() / c.slant().tan();
        assert!(turn(&hangs) > turn(&sits) * 1.04, "{} and {}", turn(&hangs), turn(&sits));
    }
    #[test]
    fn legs_move_a_bicycle_as_fast_as_legs_can() {
        let c = ride("preset = 'bicycle'", 0.0, 40.0, Pedals { throttle: 1.0, ..Default::default() });
        assert!((36.0..60.0).contains(&(c.speed() * 3.6)) && !c.s.down, "{} km/h", c.speed() * 3.6);
        assert!(c.s.gear > 3 && c.rpm() < c.desc.engine.limit * 1.05, "gear {}, {} rpm", c.s.gear, c.rpm());
        // Und bergab ohne Treten rollt es frei weiter
        let c = ride("preset = 'bicycle'", 30.0, 5.0, Pedals::default());
        assert!(c.speed() * 3.6 > 20.0 && !c.s.down, "{} km/h", c.speed() * 3.6);
    }
    #[test]
    fn a_bicycle_brakes_and_turns_without_falling() {
        let c = ride("preset = 'bicycle'", 30.0, 4.0, Pedals { brake: 1.0, ..Default::default() });
        assert!(c.speed().abs() < 1.6 && !c.s.down, "{}", c.speed());
        let c = ride("preset = 'bicycle'", 25.0, 2.0, Pedals { steer: 0.7, throttle: 0.4, ..Default::default() });
        assert!(c.slant() > 0.15 && !c.s.down && c.s.spin.y < -0.1, "{}", c.slant());
    }
}

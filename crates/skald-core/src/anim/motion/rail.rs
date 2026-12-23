//! Hände an Stangen: Geländer, Handläufe, Griffe an Wagen. Die Hand greift, wo die Stange am nächsten ist, bleibt
//! dort liegen, während die Figur weitergeht, und fasst nach, bevor der Arm zu kurz wird.
use super::super::math::{FWD, smooth, turn_to};
use glam::{Quat, Vec3};
use std::f32::consts::PI;

/// So lange dauert ein Nachfassen, Sekunden
const TIME: f32 = 0.26;

/// Wo eine Hand auf ihrer Stange ist, Meter vom Anfang
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Rail {
    at: f32,
    from: f32,
    to: f32,
    /// 0..1 beim Nachfassen
    t: f32,
    holds: bool,
    /// Zeigt der Daumen zum Anfang der Stange?
    back: bool,
    w: f32,
}
/// Der Arm, der danach greift
pub(super) struct Arm {
    pub shoulder: Vec3,
    pub long: f32,
    /// Geschwindigkeit und Blickrichtung der Figur
    pub vel: Vec3,
    pub ahead: Vec3,
    pub u: f32,
    /// Richtung zu den Knöcheln in Ruhe
    pub knuckles: Vec3,
}
impl Rail {
    /// Ein Bild weiter. Mitte der Faust, Drehung der Hand und wie sehr sie dort ist
    pub fn go(&mut self, [a, b]: [Vec3; 2], arm: &Arm, dt: f32) -> (Vec3, Quat, f32) {
        let (d, len) = ((b - a).normalize_or(Vec3::Y), a.distance(b));
        let pace = arm.vel.dot(d);
        // Ein Stück voraus, aber nur so weit, wie der Arm bequem reicht
        let mid = (arm.shoulder - a).dot(d);
        let aside = arm.shoulder.distance_squared(a + d * mid);
        let room = ((0.86 * arm.long).powi(2) - aside).max(0.0).sqrt();
        let want = (mid + (pace * 0.22 + arm.ahead.dot(d) * 0.12 * arm.u).clamp(-room, room)).clamp(0.0, len);
        let far = |x: f32| arm.shoulder.distance(a + d * x);
        let (near, lost) = (far(want) < 0.9 * arm.long, far(self.at) > 0.98 * arm.long);
        let back = d.dot(arm.ahead + Vec3::Y * 0.8) < 0.0;
        if !self.holds {
            if near {
                *self = Self { at: want, from: want, to: want, t: 1.0, holds: true, back, w: self.w };
            }
        } else if self.t >= 1.0 && (lost || (self.at - want).abs() > 0.45 * arm.u) {
            if near {
                (self.from, self.t, self.back) = (self.at, 0.0, back);
                // Bis dahin ist die Figur weiter
                self.to = (want + pace * TIME).clamp(0.0, len);
            } else {
                self.holds = !lost;
            }
        }
        if self.t < 1.0 {
            self.t = (self.t + dt / TIME).min(1.0);
            self.at = self.from + (self.to - self.from) * smooth(self.t);
        }
        // Ein kürzer gewordenes Geländer
        self.at = self.at.min(len);
        let on = if self.holds { 1.0 } else { 0.0 };
        self.w += (on - self.w).clamp(-dt / 0.25, dt / 0.25);
        let place = a + d * self.at;
        // Die Finger greifen von der Figur weg über die Stange, die Handfläche liegt oben auf
        let out = (place - arm.shoulder).with_y(0.0);
        let out = (out - d * out.dot(d)).with_y(0.0).normalize_or(arm.ahead);
        let upright = d.y.abs();
        let rod = if self.back { -d } else { d };
        let rot = turn_to((rod, out - Vec3::Y * 0.35 * (1.0 - upright)), (FWD, arm.knuckles));
        let hop = if self.t < 1.0 { (self.t * PI).sin() * 0.05 * arm.u } else { 0.0 };
        (place + Vec3::Y.lerp(-out, smooth(upright)) * hop, rot, smooth(self.w))
    }
    /// Hält sie gerade fest, statt nachzufassen?
    pub fn firm(&self) -> bool {
        self.holds && self.t >= 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn arm(at: Vec3, vel: Vec3) -> Arm {
        Arm { shoulder: at, long: 0.6, vel, ahead: Vec3::NEG_Z, u: 1.0, knuckles: Vec3::NEG_Y }
    }
    #[test]
    fn a_hand_stays_on_the_rail_while_the_walker_goes_on() {
        let bar = [Vec3::new(0.35, 0.95, 0.0), Vec3::new(0.35, 0.95, -4.0)];
        let (mut r, mut moved, mut still, mut last) = (Rail::default(), 0, 0, None::<Vec3>);
        let vel = Vec3::NEG_Z * 1.2;
        for k in 0..180 {
            let at = Vec3::new(0.18, 1.4, 0.0) + vel * k as f32 / 60.0;
            let (p, q, w) = r.go(bar, &arm(at, vel), 1.0 / 60.0);
            // Der Daumen zeigt voraus, die rechte Handfläche (−x) nach unten
            assert!((q * FWD).dot(Vec3::NEG_Z) > 0.99 && (q * Vec3::NEG_X).y < -0.8, "{q}");
            if w >= 1.0 {
                assert!(at.distance(p) < 0.66, "{k}: {}", at.distance(p));
            }
            let far = last.map_or(0.0, |l: Vec3| l.distance(p));
            assert!(far < 0.1, "{k}: {far}");
            if far > 1e-5 {
                moved += 1
            } else {
                still += 1
            }
            last = Some(p);
        }
        assert!(still > moved && moved > 20, "{still} {moved}");
        // Am Ende des Geländers lässt sie los
        for _ in 0..60 {
            r.go(bar, &arm(Vec3::new(0.18, 1.4, -6.0), Vec3::ZERO), 1.0 / 60.0);
        }
        assert!(!r.firm() && r.w == 0.0);
    }
}

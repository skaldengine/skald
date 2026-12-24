//! Hilfen für den Fahrer, jede von 0 bis 1.
use super::{Car, Pedals};
use crate::{smooth, surface::Surface};
use serde::{Deserialize, Serialize};

/// So schnell schiebt jemand sein Zweirad rückwärts, m/s
const FEET: f32 = 1.4;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Help {
    pub abs: f32,
    pub traction: f32,
    /// Bremst einzelne Räder und lenkt gegen
    pub stability: f32,
    /// Lenkt nie weiter, als der Reifen greift
    pub steer: f32,
}
impl Help {
    /// 0 Simulation, 0.5 Sport, 1 Arcade
    pub fn level(h: f32) -> Self {
        let (low, high) = ((h * 2.0).clamp(0.0, 1.0), (h * 2.0 - 1.0).clamp(0.0, 1.0));
        Self { abs: low, traction: low, stability: high, steer: low }
    }
    /// Die Zahl, aus der [`Help::level`] das machte
    pub fn overall(&self) -> f32 {
        if self.stability > 0.0 { 0.5 + self.stability * 0.5 } else { self.abs * 0.5 }
    }
}

impl Car {
    /// Vier Räder, vorn gelenkt
    pub fn on_wheels(&self) -> bool {
        self.desc.lean.is_none() && self.desc.belts.is_none()
    }
    /// Gas und Bremse, wie sie wirken: Rückwärts tauschen sie bei Automatik die Rollen, im Stand hält der Wagen sich fest
    pub(super) fn feet(&self) -> (f32, f32) {
        let Pedals { throttle, brake, .. } = self.pedals;
        let (t, b) = if self.auto && self.s.gear < 0 { (brake, throttle) } else { (throttle, brake) };
        let still = self.auto && !self.pivots() && t < 0.02 && self.s.vel.length() < 0.6 && self.s.air == 0.0;
        // Der Begrenzer der Boxengasse nimmt das Gas weg
        let t = t.min(((self.cap - self.speed()) * 0.7).clamp(0.0, 1.0));
        // Auf zwei Rädern geht es rückwärts nur mit den Füßen
        let t = if self.desc.lean.is_some() && self.s.gear < 0 {
            t.min(((FEET + self.speed()) * 1.5).clamp(0.0, 1.0))
        } else {
            t
        };
        let (t, b) = match &self.desc.lean {
            None => (t, b),
            // Wer liegt, gibt kein Gas mehr
            Some(_) if self.s.down => (0.0, 1.0),
            Some(_) => self.both_wheels(t, b),
        };
        (t.clamp(0.0, 1.0), b.clamp(0.0, 1.0).max(if still { 0.3 } else { 0.0 }))
    }
    /// Lenkung am Rad ein Stück weiter
    pub(super) fn steering(&mut self, ground: &Surface, h: f32) {
        let lock = self.desc.steering.lock.to_radians();
        let input = self.pedals.steer.clamp(-1.0, 1.0);
        let local = self.s.rot.inverse() * self.s.vel;
        let spin = self.s.rot.inverse() * self.s.spin;
        let (ahead, arm) = (-local.z, -self.fixed.hub[0].z);
        let mut want = input * lock;
        let fast = smooth(4.0, 11.0, ahead);
        if fast > 0.0 && self.help.steer > 0.0 && !self.pedals.pilot {
            // Dorthin bewegt sich die Vorderachse. Darüber hinaus nur so weit, wie der Reifen gut hält
            let course = ((local.x - spin.y * arm) / ahead).atan().clamp(-lock, lock);
            let best = self.tyres[0].best(ground).y.atan();
            let room = best * 1.08 + smooth(25.0, 6.0, ahead) * 0.1;
            // Von allein lenkt es zum Teil dahin, wohin der Wagen rutscht
            let rest = course * (0.25 * self.help.steer + 0.55 * self.help.stability);
            let ends = [(course - room).max(-lock), (course + room).min(lock)];
            let end = if input < 0.0 { ends[0] } else { ends[1] };
            let soft = rest + (end - rest) * input.abs();
            want += (soft - want) * fast * self.help.steer;
        }
        // Eine halbe Umdrehung am Lenkrad braucht etwa eine Fünftelsekunde
        let most = lock * 2.0 / self.desc.steering.turns.max(0.5) * 2.6 * (1.0 + 0.4 * self.help.stability) * h;
        self.s.steer = (self.s.steer + (want - self.s.steer).clamp(-most, most)).clamp(-lock, lock);
        let (l, bent) = (self.desc.wheelbase, self.bent());
        for i in 0..4 {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let toe = -side * self.desc.axle(i).toe.to_radians();
            let turn = if i < 2 {
                // Ackermann: Das innere Rad fährt den engeren Kreis
                let s = self.s.steer;
                let inner = (s.tan() * l / (l - side * self.desc.front.track * 0.5 * s.tan())).atan();
                s + (inner - s) * self.desc.steering.ackermann + bent
            } else {
                0.0
            };
            self.s.wheels[i].steer = turn + toe;
        }
    }
    /// Zusätzliches Bremsmoment je Rad, das den Wagen in die Richtung dreht, in die gelenkt wird
    pub(super) fn steady(&self) -> [f32; 4] {
        let k = self.help.stability.max(if self.pedals.pilot { 0.4 } else { 0.0 });
        let local = self.s.rot.inverse() * self.s.vel;
        let v = -local.z;
        if k <= 0.0 || v < 6.0 || self.s.air > 0.0 || !self.on_wheels() {
            return [0.0; 4];
        }
        let grip = self.grip.iter().sum::<f32>() / self.desc.mass;
        // Drehung nach rechts ist um y negativ
        let turn = -(self.s.rot.inverse() * self.s.spin).y;
        let want = v * self.s.steer.tan() / (self.desc.wheelbase + 0.0028 * v * v);
        let most = (0.95 * grip / v).max(0.0);
        let off = turn - want.clamp(-most, most);
        let moment = (off.abs() - 0.04).max(0.0) * self.fixed.inertia.y * 7.0 * k;
        let mut out = [0.0; 4];
        // Dreht zu weit: vorn außen bremsen. Dreht zu wenig: hinten innen
        let right = off > 0.0;
        let over = off * turn > 0.0;
        let i = match (over, right) {
            (true, true) => 0,
            (true, false) => 1,
            (false, true) => 2,
            (false, false) => 3,
        };
        let a = self.desc.axle(i);
        out[i] = (moment / (a.track * 0.5) * a.radius).min(self.desc.brakes.torque * 0.3);
        out
    }
}

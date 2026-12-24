//! Die Haltung, in der man eine Figur gerade sieht, in den Zahlen der Bewegungssuche.
use super::super::{
    animator::Animator,
    motion::matching::{Row, WIDTH, apart},
};
use glam::{Quat, Vec3};
use skald_asset::motion::Spot;

/// Haltung und Schwung eines Augenblicks, von der Stelle der Figur aus gesehen
#[derive(Clone, Copy, Debug)]
pub struct Stance {
    pub legs: Row,
    /// Handgelenke: Ein zweiter Hieb beginnt am besten da, wo der erste die Klinge gelassen hat
    pub hands: [Vec3; 2],
}
impl Stance {
    /// Wie sehr ein Wechsel dazwischen auffällt
    pub fn apart(&self, o: &Self) -> f32 {
        let hand = |k: usize| self.hands[k].distance_squared(o.hands[k]) / 0.25;
        apart(&self.legs, &o.legs) + 0.3 * (hand(0) + hand(1))
    }
}
impl Animator {
    /// Hände, Füße, ihr Tempo und das der Hüfte aus den letzten zwei Bildern, von `at` aus gesehen und auf 1,80 m bezogen.
    /// `None`: noch nicht zu sehen, oder kein Mensch
    pub fn bearing(&self, at: Spot, scale: f32, dt: f32) -> Option<Stance> {
        if self.is_fresh() || !self.rig.human() || self.past.len() != self.global.len() || dt < 1e-4 {
            return None;
        }
        let u = (self.rig.unit() * scale).max(1e-3);
        let ball = |all: &[(Quat, Vec3)], k: usize| {
            let foot = all[self.rig.leg[k].c];
            self.rig.toe[k].map_or_else(|| foot.1 + foot.0 * (Vec3::new(0.0, -0.055, -0.14) * u), |t| all[t].1)
        };
        let three = |all: &[(Quat, Vec3)]| [ball(all, 0), ball(all, 1), all[self.rig.spine[0]].1];
        let (a, b, back) = (three(&self.past), three(&self.global), at.turn().inverse());
        let mut r = [0.0; WIDTH];
        for k in 0..3 {
            let v = (back * (b[k] - a[k]) / (dt * u)).clamp_length_max(12.0);
            r[6 + k * 3..9 + k * 3].copy_from_slice(&v.to_array());
            if k < 2 {
                r[k * 3..3 + k * 3].copy_from_slice(&(back * (b[k] - at.pos) / u).to_array());
            }
        }
        let hand = |k: usize| back * (self.global[self.rig.arm[k].c].1 - at.pos) / u;
        Some(Stance { legs: r, hands: [0, 1].map(hand) })
    }
}

//! Hände am Lenkrad: Sie halten den Kranz, drehen mit und fassen nach, bevor sich der Arm verknotet, eine nach der
//! anderen. Wer beim Lenken eine Waffe hält oder den Arm für etwas anderes braucht, lässt los.
use super::{
    hold::{Grip, Hold},
    math::{damp, smooth},
};
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// Hier liegen die Hände auf dem Kranz, Bogenmaß von rechts nach oben: links, rechts
const REST: [f32; 2] = [PI - 0.15, 0.15];
/// Weiter dreht eine Hand nicht mit, und so weit geht sie, wenn die andere gerade nicht halten kann
const FAR: f32 = 1.2;
const MOST: f32 = 2.0;
/// Beim Nachfassen greift sie so weit vor
const MORE: f32 = 0.5;
/// So lange dauert das, Sekunden
const TIME: f32 = 0.26;

/// Ein Lenkrad in der Welt
#[derive(Clone, Copy, Debug)]
pub struct Rim {
    pub at: Vec3,
    /// Lage ohne die Lenkung: x rechts, y oben, z zum Fahrer
    pub q: Quat,
    /// Radius bis zur Mitte des Kranzes und der des Kranzes selbst
    pub radius: f32,
    pub round: f32,
    /// Lenkung nach rechts, Bogenmaß
    pub turn: f32,
}
#[derive(Clone, Copy, Debug)]
struct Hand {
    /// Stelle auf dem Kranz, dreht sich mit ihm
    on: f32,
    /// Winkel im Raum, bei dem das Nachfassen begann, und 0..1 der Weg
    from: f32,
    t: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hands {
    hand: Option<[Hand; 2]>,
    w: f32,
}
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
impl Rim {
    /// Griff bei Winkel `a` im Raum, `off` Meter vor dem Kranz
    fn grip(&self, a: f32, off: f32, w: f32) -> Grip {
        let (out, back) = (self.q * Vec3::new(a.cos(), a.sin(), 0.0), self.q * Vec3::Z);
        // Von außen um den Kranz, der Handrücken etwas zum Fahrer
        let side = (out + back * 0.45).normalize();
        let at = self.at + out * self.radius + side * self.round + back * off;
        let round = if off > 0.012 { 0.0 } else { self.round };
        Grip { at, out: side, up: -back, bend: if round > 0.0 { 78.0 } else { 25.0 }, round, w }
    }
}
impl Hands {
    pub fn drop(&mut self) {
        *self = Self::default();
    }
    /// Ein Bild weiter. `w`: wie sehr die Hände gerade am Lenkrad sein sollen
    pub fn steer(&mut self, r: &Rim, w: f32, u: f32, dt: f32) -> Option<Hold> {
        self.w += (w - self.w) * damp(9.0, dt);
        if self.w < 0.01 {
            if w <= 0.0 {
                self.drop();
            }
            return None;
        }
        let hands = self.hand.get_or_insert_with(|| REST.map(|a| Hand { on: a + r.turn, from: a, t: 1.0 }));
        for k in 0..2 {
            let other = hands[1 - k].t >= 1.0;
            let h = &mut hands[k];
            h.t = (h.t + dt / TIME).min(1.0);
            let off = wrap(h.on - r.turn - REST[k]);
            if h.t >= 1.0 && off.abs() > if other { FAR } else { MOST } {
                let to = REST[k] - off.signum() * MORE;
                *h = Hand { on: to + r.turn, from: REST[k] + off, t: 0.0 };
            }
        }
        let place = |k: usize| {
            let h = &hands[k];
            // Den kurzen Weg, und immer an der eigenen Seite entlang
            let (a, b) = (h.from - REST[k], wrap(h.on - r.turn - REST[k]));
            let a = REST[k] + a + (b - a) * smooth(h.t);
            let off = if h.t < 1.0 { (h.t * PI).sin() * 0.055 * u } else { 0.0 };
            r.grip(a, off, smooth(self.w.min(1.0)))
        };
        let hand = [place(0), place(1)];
        Some(Hold {
            hand,
            foot: Default::default(),
            body: Quat::IDENTITY,
            point: 0.0,
            floor: f32::MIN,
            rock: [None; 4],
            walks: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rim(turn: f32) -> Rim {
        Rim { at: Vec3::ZERO, q: Quat::IDENTITY, radius: 0.18, round: 0.015, turn }
    }
    #[test]
    fn hands_turn_with_the_wheel_and_never_let_go_together() {
        let mut h = Hands::default();
        for _ in 0..60 {
            h.steer(&rim(0.0), 1.0, 1.0, 1.0 / 60.0);
        }
        let g = h.steer(&rim(0.0), 1.0, 1.0, 1.0 / 60.0).unwrap().hand;
        // Links und rechts, die Finger zeigen vom Fahrer weg
        assert!(g[0].at.x < -0.17 && g[1].at.x > 0.17 && g[0].up.z < -0.9, "{g:?}");
        // Eine Umdrehung nach rechts in drei Sekunden
        let mut last = g.map(|g| g.at);
        for k in 1..=180 {
            let turn = k as f32 / 180.0 * TAU;
            let g = h.steer(&rim(turn), 1.0, 1.0, 1.0 / 60.0).unwrap().hand;
            assert!(g.iter().any(|g| g.round > 0.0), "{k}: both hands are off the wheel");
            for (a, b) in g.iter().zip(&mut last) {
                assert!(a.at.distance(*b) < 0.06, "{k}: {}", a.at.distance(*b));
                assert!((a.at.truncate().length() - 0.193).abs() < 0.01, "{}", a.at);
                *b = a.at;
            }
        }
        // Losgelassen kommt nichts mehr
        for _ in 0..90 {
            h.steer(&rim(0.0), 0.0, 1.0, 1.0 / 60.0);
        }
        assert!(h.steer(&rim(0.0), 0.0, 1.0, 1.0 / 60.0).is_none() && h.hand.is_none());
    }
}

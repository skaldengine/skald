//! Knoten im Gedränge lösen: Wer nicht vorankommt, weicht nach rechts aus. Tun das alle, dreht sich der Knoten auf.
use super::{Mate, Ways};
use glam::Vec2;

/// So weit dreht sich der Wunsch höchstens, in rad
const MOST: f32 = 1.2;

/// Gedächtnis eines Gehenden: wie sehr er gerade feststeckt, 0 bis 1
#[derive(Clone, Copy, Debug, Default)]
pub struct Jam(pub f32);

impl Jam {
    /// Sind genug andere vor ihm, dass es ein Gedränge ist?
    pub fn crowded(w: &Ways, mates: &[Mate]) -> bool {
        let front = |m: &&Mate| {
            let d = m.at - w.at;
            d.dot(w.want) > 0.0 && d.length() < w.radius + m.radius + 1.4
        };
        mates.iter().filter(front).count() >= 2
    }
    /// Gewünschte Richtung und Tempo, wie sie im Gedränge gelten
    pub fn turn(&mut self, vel: Vec2, want: Vec2, crowded: bool, dt: f32) -> Vec2 {
        let top = want.length();
        let behind = if crowded && top > 0.3 { (1.0 - vel.dot(want) / (top * top)).clamp(0.0, 1.0) } else { 0.0 };
        let rate = if behind > self.0 { 3.0 } else { 0.3 };
        self.0 += (behind - self.0) * (rate * dt).min(1.0);
        if self.0 < 0.02 { want } else { Vec2::from_angle(self.0 * MOST).rotate(want) }
    }
}

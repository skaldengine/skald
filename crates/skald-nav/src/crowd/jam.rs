use super::{Mate, Ways};
use glam::Vec2;

const MOST: f32 = 1.2;

#[derive(Clone, Copy, Debug, Default)]
pub struct Jam(pub f32);

impl Jam {
    pub fn crowded(w: &Ways, mates: &[Mate]) -> bool {
        let front = |m: &&Mate| {
            let d = m.at - w.at;
            d.dot(w.want) > 0.0 && d.length() < w.radius + m.radius + 1.4
        };
        mates.iter().filter(front).count() >= 2
    }
    pub fn turn(&mut self, vel: Vec2, want: Vec2, crowded: bool, dt: f32) -> Vec2 {
        let top = want.length();
        let behind = if crowded && top > 0.3 { (1.0 - vel.dot(want) / (top * top)).clamp(0.0, 1.0) } else { 0.0 };
        let rate = if behind > self.0 { 3.0 } else { 0.3 };
        self.0 += (behind - self.0) * (rate * dt).min(1.0);
        if self.0 < 0.02 { want } else { Vec2::from_angle(self.0 * MOST).rotate(want) }
    }
}

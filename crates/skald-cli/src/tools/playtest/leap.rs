//! Wo kein Weg zu Fuß weiterführt: über Lücken springen, unter Niedrigem hindurch. So probiert es auch ein Mensch.
use super::{hands::Hands, sight::Sight};
use glam::Vec3;
use skald_core::world::World;

/// So lange hält er die Taste für einen weiten Sprung, und so lange bleibt er geduckt, Sekunden
const HIGH: f32 = 0.35;
const LOW: f32 = 1.6;

#[derive(Default)]
pub struct Leap {
    /// Läuft geradeaus auf sein Ziel zu, weil kein Weg hinführt
    pub straight: bool,
    jump: f32,
    low: f32,
}
impl Leap {
    /// Einmal geduckt versuchen
    pub fn duck(&mut self, t: f32) {
        self.low = t + LOW;
    }
    /// In jedem Bild, `dir`: wohin er läuft
    pub fn go(&mut self, w: &World, s: &Sight, dir: Vec3, hands: &mut Hands) {
        if s.t < self.low {
            hands.hold("crouch", s.t);
        }
        if s.t < self.jump {
            hands.hold("jump", s.t);
        } else if self.straight && dir.length() > 0.3 && s.t > self.jump + 0.1 && self.needed(w, s, dir) {
            self.jump = s.t + HIGH;
        }
    }
    /// Am Boden: gleich hört er auf. In der Luft: es geht abwärts, und unter ihm ist nichts
    fn needed(&self, w: &World, s: &Sight, dir: Vec3) -> bool {
        let gone = |ahead: f32| {
            let from = s.pos + dir.normalize() * ahead + Vec3::Y * 0.5;
            w.phys.ray(from, Vec3::NEG_Y, 3.0, w.height.as_deref()).is_none()
        };
        if s.grounded { gone(0.6) } else { s.rise < -2.0 && gone(0.0) && gone(0.8) }
    }
}

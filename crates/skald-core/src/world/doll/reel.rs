//! Taumeln: Ein harter Treffer schiebt den ganzen Körper. Die Füße müssen hinterher, erst danach steht die Figur wieder
//! fest. Welche Schritte sie dabei macht, sucht sich ihre Bewegung selbst aus.
use super::{FallDesc, Fate};
use crate::world::{Char, World};
use glam::Vec3;

/// Kleinere Stöße in m/s federn die Beine ab, größere als dieser würden sie immer umwerfen
const LEAST: f32 = 0.25;
const MOST: f32 = 4.0;

impl World {
    /// Stoß in Ns gegen eine Figur. `true`: Er hat sie umgeworfen
    pub fn stagger(&mut self, id: u32, impulse: Vec3, at: Vec3) -> bool {
        let Some(e) = self.get_mut(id) else { return false };
        let weight = e.scale.x.powi(3);
        let Some(c) = e.char.as_mut().filter(|c| !c.frozen && c.mount.is_none()) else { return false };
        // Wer hängt, klettert oder schwimmt, hat keine Füße zum Taumeln. Zu Fuß geht es ihm wie allen
        if c.travel.as_ref().is_some_and(|t| t.attached()) {
            return false;
        }
        if c.doll.as_ref().is_some_and(|d| d.fate != Fate::Struck) {
            return false;
        }
        let r = &c.desc.ragdoll;
        let speed = impulse / (c.desc.weight * weight);
        if r.knock > 0.0 && speed.length() > r.knock {
            let d = FallDesc { impulse: Some(impulse), at: Some(at), ..Default::default() };
            return self.fall(id, &d).is_ok();
        }
        let push = Vec3::new(speed.x, 0.0, speed.z) * r.stagger;
        let hard = push.length();
        if hard < LEAST || !c.grounded {
            return false;
        }
        c.vel += push.clamp_length_max(MOST);
        c.reel = c.reel.max((0.2 + 0.25 * hard).min(1.1));
        false
    }
}
impl Char {
    /// Wohin sie gerade wirklich will: Auf einem Knie geht niemand weiter
    pub fn wish(&self) -> Vec3 {
        if self.anim.kneels() { Vec3::ZERO } else { self.want }
    }
    /// Wie schnell sie ihre Geschwindigkeit ändern kann, m/s². Wer taumelt, hat kaum Halt
    pub fn grip(&self) -> f32 {
        self.accel * (1.0 - 0.85 * (self.reel / 0.25).min(1.0))
    }
}

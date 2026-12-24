//! Von der Welt im Studio auf sein Bild und zurück: So liegt Gezeichnetes genau über der Figur und lässt sich ziehen.
use crate::preview::View;
use egui::{Pos2, Rect, Vec2, vec2};
use glam::{Quat, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Lens {
    /// Hier ist das Bild zu sehen, es ist quadratisch
    pub rect: Rect,
    pos: Vec3,
    ahead: Vec3,
    right: Vec3,
    up: Vec3,
    /// Halbe Breite des Bildes in einem Meter Abstand
    half: f32,
}
impl Lens {
    pub fn new(v: View, rect: Rect) -> Self {
        let ahead = (v.target - v.pos).normalize_or(Vec3::NEG_Z);
        let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        let half = (v.fov.to_radians() / 2.0).tan();
        Self { rect, pos: v.pos, ahead, right, up: right.cross(ahead), half }
    }
    /// Stelle im Bild, `None` hinter der Kamera
    pub fn at(&self, p: Vec3) -> Option<Pos2> {
        let (d, k) = (p - self.pos, self.scale(p)?);
        Some(self.rect.center() + vec2(d.dot(self.right), -d.dot(self.up)) * k)
    }
    /// Punkte im Bild je Meter dort, wo `p` ist
    pub fn scale(&self, p: Vec3) -> Option<f32> {
        let far = (p - self.pos).dot(self.ahead);
        (far > 0.01).then(|| self.rect.width() / (2.0 * self.half * far))
    }
    /// So weit rückt `p`, wenn die Maus um `by` weitergeht. `deep`: auf und ab holt es heran und schiebt es weg
    pub fn pull(&self, p: Vec3, by: Vec2, deep: bool) -> Vec3 {
        let k = 1.0 / self.scale(p).unwrap_or(1e6);
        let down = if deep { -self.ahead } else { -self.up };
        (self.right * by.x + down * by.y) * k
    }
    /// Drehung, bei der die Seite, die man sieht, der Maus folgt. `roll`: im Bild, im Uhrzeigersinn
    pub fn spin(&self, by: Vec2, roll: bool) -> Quat {
        let axis = if roll { self.ahead * by.x } else { self.up * by.x + self.right * by.y };
        Quat::from_scaled_axis(axis * 0.5f32.to_radians())
    }
    /// Nach rechts im Bild
    pub fn across(&self) -> Vec3 {
        self.right
    }
    /// Zeigt eine Richtung im Bild eher nach rechts?
    pub fn rightwards(&self, d: Vec3) -> bool {
        d.dot(self.right) >= 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    fn front() -> Lens {
        // Vor einer Figur, die nach −z blickt: Ihre rechte Seite ist im Bild links
        let v = View { pos: Vec3::new(0.0, 1.0, -4.0), target: Vec3::Y, fov: 28.0 };
        Lens::new(v, Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 200.0)))
    }
    #[test]
    fn what_is_pulled_stays_under_the_mouse() {
        let (l, p) = (front(), Vec3::new(0.3, 1.2, -0.2));
        let at = l.at(p).unwrap();
        assert!(at.x < 100.0 && at.y < 100.0, "{at:?}");
        let by = vec2(17.0, -9.0);
        let new = l.at(p + l.pull(p, by, false)).unwrap();
        assert!((new - (at + by)).length() < 0.01, "{new:?}");
        assert!(l.pull(p, vec2(0.0, 10.0), true).z < 0.0);
        assert!(l.at(Vec3::new(0.0, 1.0, -5.0)).is_none());
    }
    #[test]
    fn the_side_one_sees_follows_the_mouse() {
        let l = front();
        let near = Vec3::new(0.0, 1.0, -0.2);
        let seen = |q: Quat| l.at(Vec3::Y + q * (near - Vec3::Y)).unwrap() - pos2(100.0, 100.0);
        assert!(seen(l.spin(vec2(20.0, 0.0), false)).x > 0.5);
        assert!(seen(l.spin(vec2(0.0, 20.0), false)).y > 0.5);
    }
}

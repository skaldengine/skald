//! Die Kamera des Editors: Ort und zwei Winkel, dazu der Punkt, um den sie kreist.
use glam::{EulerRot, Quat, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cam {
    pub pos: Vec3,
    /// Grad um die Hochachse, 0 blickt nach −z, positiv dreht nach links
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
    /// Abstand des Punktes, um den sie kreist
    pub dist: f32,
}
impl Default for Cam {
    fn default() -> Self {
        Self { pos: Vec3::new(6.0, 5.0, 8.0), yaw: 37.0, pitch: -24.0, fov: 55.0, dist: 10.0 }
    }
}
impl Cam {
    pub fn looking(pos: Vec3, target: Vec3, fov: f32) -> Self {
        let d = target - pos;
        let n = d.normalize_or(Vec3::NEG_Z);
        // Genau senkrecht gibt es keine Himmelsrichtung, dort liegt −z im Bild oben, siehe Camera::view
        let yaw = if n.x.hypot(n.z) < 1e-5 { 0.0 } else { (-n.x).atan2(-n.z).to_degrees() };
        Self { pos, yaw, pitch: n.y.clamp(-1.0, 1.0).asin().to_degrees(), fov, dist: d.length().max(0.5) }
    }
    pub fn rot(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw.to_radians(), self.pitch.to_radians(), 0.0)
    }
    pub fn forward(&self) -> Vec3 {
        self.rot() * Vec3::NEG_Z
    }
    pub fn right(&self) -> Vec3 {
        self.rot() * Vec3::X
    }
    pub fn up(&self) -> Vec3 {
        self.rot() * Vec3::Y
    }
    pub fn pivot(&self) -> Vec3 {
        self.pos + self.forward() * self.dist
    }
    pub fn turn(&mut self, yaw: f32, pitch: f32) {
        self.yaw = (self.yaw + yaw).rem_euclid(360.0);
        // Nie ganz senkrecht: dort hat die Kamera kein Oben mehr
        self.pitch = (self.pitch + pitch).clamp(-89.5, 89.5);
    }
    pub fn orbit(&mut self, yaw: f32, pitch: f32) {
        let p = self.pivot();
        self.turn(yaw, pitch);
        self.pos = p - self.forward() * self.dist;
    }
    /// So hinstellen, dass die Kugel das Bild gut füllt
    pub fn focus(&self, mid: Vec3, r: f32) -> Self {
        let dist = (r.max(0.15) / (self.fov.to_radians() * 0.5).tan() * 1.6).max(0.4);
        Self { pos: mid - self.forward() * dist, dist, ..*self }
    }
    /// Weiches Gleiten. Rückgabe: angekommen
    pub fn glide(&mut self, to: &Cam, dt: f32) -> bool {
        let k = 1.0 - (-dt * 14.0).exp();
        let turn = (to.yaw - self.yaw + 540.0).rem_euclid(360.0) - 180.0;
        self.pos = self.pos.lerp(to.pos, k);
        self.yaw = (self.yaw + turn * k).rem_euclid(360.0);
        self.pitch += (to.pitch - self.pitch) * k;
        self.dist += (to.dist - self.dist) * k;
        self.fov += (to.fov - self.fov) * k;
        if self.pos.distance(to.pos) < 0.002 * to.dist && turn.abs() < 0.05 {
            *self = *to;
            return true;
        }
        false
    }
}

/// Blick entlang einer Achse
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Side {
    Top,
    Bottom,
    Front,
    Back,
    Left,
    Right,
}
/// So schmal, dass Fluchtlinien im Bild parallel laufen: aus der Ferne wie eine Planansicht
const NARROW: f32 = 1.2;
impl Side {
    pub const ALL: [Side; 6] = [Side::Top, Side::Bottom, Side::Front, Side::Back, Side::Left, Side::Right];
    pub fn angles(self) -> (f32, f32) {
        match self {
            Side::Top => (0.0, -89.5),
            Side::Bottom => (0.0, 89.5),
            Side::Front => (0.0, 0.0),
            Side::Back => (180.0, 0.0),
            Side::Left => (270.0, 0.0),
            Side::Right => (90.0, 0.0),
        }
    }
    /// Achse, entlang der geblickt wird
    pub fn axis(self) -> usize {
        match self {
            Side::Top | Side::Bottom => 1,
            Side::Front | Side::Back => 2,
            Side::Left | Side::Right => 0,
        }
    }
    /// Derselbe Ausschnitt am Drehpunkt, aus großer Entfernung
    pub fn of(self, c: &Cam) -> Cam {
        let (yaw, pitch) = self.angles();
        let half = c.dist * (c.fov.to_radians() * 0.5).tan();
        let dist = half / (NARROW.to_radians() * 0.5).tan();
        let mut o = Cam { yaw, pitch, fov: NARROW, dist, ..*c };
        o.pos = c.pivot() - o.forward() * dist;
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn looking_faces_the_target() {
        for t in [Vec3::new(1.0, 2.0, -5.0), Vec3::new(-4.0, 0.5, 3.0), Vec3::new(3.0, -1.0, 0.2)] {
            let c = Cam::looking(Vec3::ONE, t, 50.0);
            assert!(c.pivot().distance(t) < 1e-3, "{t} {}", c.pivot());
        }
    }
    #[test]
    fn orbit_keeps_the_pivot() {
        let mut c = Cam::default();
        let p = c.pivot();
        c.orbit(40.0, -12.0);
        assert!(c.pivot().distance(p) < 1e-3);
    }
    #[test]
    fn sides_show_the_same_height() {
        let c = Cam::default();
        for s in Side::ALL {
            let o = s.of(&c);
            assert!(o.pivot().distance(c.pivot()) < 0.05);
            let h = |c: &Cam| c.dist * (c.fov.to_radians() * 0.5).tan();
            assert!((h(&o) - h(&c)).abs() < 1e-3);
        }
    }
}

//! Die Kamera, wie das Spiel sie stellt.
use super::Lens;
use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub pos: Vec3,
    pub target: Vec3,
    /// Vertikaler Blickwinkel in Grad
    pub fov: f32,
    pub roll: f32,
    /// Schärfeebene in Metern, Blende 0 = alles scharf
    pub focus: f32,
    pub aperture: f32,
    /// Bis zu diesem Abstand wird Unbewegtes in der Bildmitte durchsichtig, 0 = aus
    pub see_through: f32,
    pub lens: Lens,
    /// Wackeln einer Handkamera, 0 = Stativ
    pub sway: f32,
}
impl Camera {
    /// Aus der Welt vor das Auge: x rechts, y oben, −z vorn
    pub fn view(&self) -> Mat4 {
        let d = (self.target - self.pos).normalize_or(Vec3::NEG_Z);
        let up = Mat4::from_axis_angle(d, self.roll.to_radians()).transform_vector3(Vec3::Y);
        Mat4::look_at_rh(self.pos, self.target, up)
    }
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            pos: Vec3::new(0.0, 2.0, 5.0),
            target: Vec3::ZERO,
            fov: 50.0,
            roll: 0.0,
            focus: 4.0,
            aperture: 0.0,
            see_through: 0.0,
            lens: Lens::default(),
            sway: 0.0,
        }
    }
}

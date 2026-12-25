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
    /// Dasselbe nur für Pflanzen: alles, was sich im Wind wiegt
    pub see_plants: f32,
    pub lens: Lens,
    /// Wackeln einer Handkamera, 0 = Stativ
    pub sway: f32,
}
impl Camera {
    /// Aus der Welt vor das Auge: x rechts, y oben, −z vorn
    pub fn view(&self) -> Mat4 {
        let d = (self.target - self.pos).normalize_or(Vec3::NEG_Z);
        // Genau senkrecht zeigt y nirgendwohin: Dann liegt −z im Bild oben, wie bei einem Blick kurz daneben
        let up = if d.x.hypot(d.z) < 1e-5 { Vec3::Z * d.y.signum() } else { Vec3::Y };
        let up = Mat4::from_axis_angle(d, self.roll.to_radians()).transform_vector3(up);
        Mat4::look_to_rh(self.pos, d, up)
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
            see_plants: 0.0,
            lens: Lens::default(),
            sway: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn straight_down_and_nowhere_are_views_too() {
        let look = |pos, target| Camera { pos, target, ..Default::default() }.view();
        let down = look(Vec3::Y * 20.0, Vec3::ZERO);
        assert!(down.is_finite() && down.transform_vector3(Vec3::NEG_Z).y > 0.999);
        // Kurz daneben sieht es genauso aus
        let near = look(Vec3::new(0.0, 20.0, 0.01), Vec3::ZERO);
        assert!((down.transform_point3(Vec3::X) - near.transform_point3(Vec3::X)).length() < 0.02);
        assert!(look(Vec3::ZERO, Vec3::Y).is_finite() && look(Vec3::ONE, Vec3::ONE).is_finite());
    }
}

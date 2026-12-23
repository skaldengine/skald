//! Die Kamera, wie das Spiel sie stellt.
use glam::Vec3;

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
    /// Wackeln einer Handkamera, 0 = Stativ
    pub sway: f32,
    /// Stauchung der Linse, 1 = gewöhnlich, 2 = anamorphotisch
    pub squeeze: f32,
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
            sway: 0.0,
            squeeze: 1.0,
        }
    }
}

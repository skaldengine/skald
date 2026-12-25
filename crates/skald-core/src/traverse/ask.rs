use super::ctx::level;
use glam::Vec3;

#[derive(Clone, Copy, Debug, Default)]
pub struct Ask {
    pub x: f32,
    pub y: f32,
    pub view: Vec3,
    pub jump: bool,
    pub drop: bool,
    pub fast: bool,
    pub rise: bool,
    pub sink: bool,
}
impl Ask {
    pub fn right(&self) -> Vec3 {
        level(self.view).cross(Vec3::Y).normalize_or(Vec3::X)
    }
    pub fn way(&self) -> Vec3 {
        (level(self.view).normalize_or(Vec3::NEG_Z) * self.y + self.right() * self.x).clamp_length_max(1.0)
    }
    pub fn side(&self, right: Vec3) -> f32 {
        let turn = if self.right().dot(right) < -0.25 { -1.0 } else { 1.0 };
        if self.x.abs() < 0.15 { 0.0 } else { self.x * turn }
    }
    pub fn away(&self, n: Vec3) -> bool {
        self.way().dot(n) > 0.6
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Free {
    #[default]
    Marked,
    Soil,
    None,
}
#[derive(Clone, Copy, Debug)]
pub struct Opts {
    pub free: Free,
    pub auto: bool,
    pub swim: bool,
    pub grab: bool,
    pub jump: f32,
}
impl Default for Opts {
    fn default() -> Self {
        Self { free: Free::Marked, auto: true, swim: true, grab: true, jump: 6.2 }
    }
}

use glam::{Quat, Vec3};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Place {
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: Vec3,
}
impl Default for Place {
    fn default() -> Self {
        Self { pos: Vec3::ZERO, rot: Quat::IDENTITY, scale: Vec3::ONE }
    }
}
impl Place {
    pub fn at(pos: Vec3) -> Self {
        Self { pos, ..Self::default() }
    }
    pub fn below(self, local: Self) -> Self {
        Self {
            pos: self.pos + self.rot * (self.scale * local.pos),
            rot: (self.rot * local.rot).normalize(),
            scale: self.scale * local.scale,
        }
    }
    pub fn seen_from(self, parent: Self) -> Self {
        let back = parent.rot.inverse();
        let shrink = Vec3::from_array(parent.scale.to_array().map(|s| if s == 0.0 { 0.0 } else { 1.0 / s }));
        Self {
            pos: back * (self.pos - parent.pos) * shrink,
            rot: (back * self.rot).normalize(),
            scale: self.scale * shrink,
        }
    }
    pub fn is_near(self, other: Self, much: f32) -> bool {
        self.pos.abs_diff_eq(other.pos, much)
            && self.scale.abs_diff_eq(other.scale, much)
            && 1.0 - self.rot.dot(other.rot).abs() <= much
    }
}

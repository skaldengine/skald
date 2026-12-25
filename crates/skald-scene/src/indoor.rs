use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_render::Room;

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct IndoorDesc {
    pub pos: Vec3,
    pub size: Vec3,
    pub turn: f32,
    pub amount: f32,
    pub fade: f32,
}
impl Default for IndoorDesc {
    fn default() -> Self {
        Self { pos: Vec3::ZERO, size: Vec3::splat(10.0), turn: 0.0, amount: 1.0, fade: 0.2 }
    }
}
impl IndoorDesc {
    pub fn room(&self) -> Room {
        Room { pos: self.pos, half: self.size * 0.5, turn: self.turn, amount: self.amount, fade: self.fade }
    }
}

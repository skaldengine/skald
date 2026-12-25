use crate::{RoomGpu, View};
use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub pos: Vec3,
    pub half: Vec3,
    pub turn: f32,
    pub amount: f32,
    pub fade: f32,
}
impl Room {
    fn at(&self, p: Vec3) -> f32 {
        let (s, c) = self.turn.to_radians().sin_cos();
        let d = p - self.pos;
        let q = self.half.abs() - Vec3::new(d.x * c - d.z * s, d.y, d.x * s + d.z * c).abs();
        self.amount.clamp(0.0, 1.0) * (q.min_element() / self.fade.max(1e-3)).clamp(0.0, 1.0)
    }
    pub(crate) fn gpu(&self) -> RoomGpu {
        let (s, c) = self.turn.to_radians().sin_cos();
        RoomGpu {
            pos: self.pos.into(),
            amount: self.amount.clamp(0.0, 1.0),
            half: self.half.abs().into(),
            fade: self.fade.max(1e-3),
            turn: [c, s],
            pad: [0.0; 2],
        }
    }
}
impl View {
    pub fn indoor_at(&self, p: Vec3) -> f32 {
        self.rooms.iter().map(|r| r.at(p)).fold(self.env.indoor.clamp(0.0, 1.0), f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_turned_box_begins_softly() {
        let r =
            Room { pos: Vec3::new(5.0, 1.0, 0.0), half: Vec3::new(4.0, 2.0, 1.0), turn: 90.0, amount: 1.0, fade: 0.5 };
        assert_eq!(r.at(Vec3::new(5.0, 1.0, 3.0)), 1.0);
        assert_eq!(r.at(Vec3::new(8.0, 1.0, 0.0)), 0.0);
        assert!((r.at(Vec3::new(5.0, 1.0, 3.75)) - 0.5).abs() < 1e-4);
    }
}

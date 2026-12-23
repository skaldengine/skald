//! Innenräume: Dort gilt das Licht des Himmels nicht, solange kein Strahl ihn findet.
use crate::RoomGpu;
use glam::Vec3;

/// Kasten, um die Hochachse gedreht
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub pos: Vec3,
    /// Halbe Kanten
    pub half: Vec3,
    /// In Grad
    pub turn: f32,
    /// 0 = wie im Freien, 1 = ganz innen
    pub amount: f32,
    /// Weicher Rand nach innen, in Metern
    pub fade: f32,
}
impl Room {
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

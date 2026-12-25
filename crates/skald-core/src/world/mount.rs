use super::Char;
use crate::anim::{Reins, SeatDesc};
use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Mount {
    pub on: u32,
    pub k: f32,
    pub rate: f32,
    pub side: f32,
    pub from: Vec3,
    pub turn: f32,
    pub place: Option<Vec3>,
    pub chair: Option<Chair>,
    pub reins: Reins,
}
impl Char {
    pub fn saddle(&self) -> Option<(usize, &SeatDesc)> {
        let rig = &self.anim.rig;
        if let Some(p) = &rig.beast {
            return p.seat.as_ref().map(|(b, d)| (*b, d));
        }
        let d = self.desc.seat.as_ref()?;
        Some((rig.bone(&d.bone)?, d))
    }
    pub fn course(&self) -> f32 {
        let Some((b, _)) = self.saddle().filter(|_| self.anim.rig.free.is_some()) else { return self.yaw };
        let d = self.anim.global[b].0 * Vec3::NEG_Z;
        (-d.x).atan2(-d.z).to_degrees()
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Chair {
    pub at: Vec3,
    pub yaw: f32,
    pub legs: [f32; 2],
    pub out: Vec3,
    pub aim: Option<Vec3>,
    pub wheel: Wheel,
}
#[derive(Clone, Copy, Debug, Default)]
pub enum Wheel {
    #[default]
    Own,
    None,
    At {
        at: Vec3,
        tilt: f32,
        radius: f32,
        round: f32,
    },
}

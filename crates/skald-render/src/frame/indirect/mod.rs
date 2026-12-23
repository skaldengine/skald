//! Licht aus der Umgebung: wo drinnen ist.
mod data;

pub use data::RoomGpu;

use crate::View;
use data::{IndirectGpu, ROOMS};
use glam::Vec3;
use skald_gpu::Cmd;

/// Adresse von allem, was die Shader über das Licht der Umgebung wissen
pub fn data(cmd: &Cmd, v: &View, cam: Vec3) -> u64 {
    let mut rooms: Vec<_> = v.rooms.iter().filter(|r| r.amount > 0.0).collect();
    let far = |r: &crate::Room| (r.pos.distance(cam) - r.half.length()).max(0.0);
    rooms.sort_by(|a, b| far(a).total_cmp(&far(b)));
    rooms.truncate(ROOMS);
    let list: Vec<RoomGpu> = rooms.into_iter().map(|r| r.gpu()).collect();
    let g = IndirectGpu {
        rooms: if list.is_empty() { 0 } else { cmd.data(&list) },
        rooms_n: list.len() as u32,
        indoor: v.env.indoor.clamp(0.0, 1.0),
    };
    cmd.data(&[g])
}

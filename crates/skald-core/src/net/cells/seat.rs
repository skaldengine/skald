use super::{F, Seen};
use crate::{
    anim::Reins,
    world::{Char, Mount, World},
};
use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Seat {
    on: u32,
    k: f32,
    way: u8,
}
pub(super) fn mount(c: &Char) -> Option<Mount> {
    c.mount.filter(|m| m.chair.is_none())
}
pub(super) fn way(m: &Mount) -> u8 {
    let hands = match m.reins {
        Reins::Both => 0,
        Reins::Left => 4,
        Reins::None => 8,
    };
    (m.side > 0.0) as u8 + 2 * (m.rate < 0.0) as u8 + hands
}
impl Seen<'_> {
    pub fn seat(&self, ent: impl Fn(u16) -> Option<u32>) -> Option<Seat> {
        let on = self.thing(F::Horse)?.and_then(ent)?;
        Some(Seat { on, k: self.number(F::Sat)? as f32, way: self.number(F::Way)? as u8 })
    }
}
impl Seat {
    pub fn put(seat: Option<Self>, w: &mut World, ent: u32) -> bool {
        let old = w.get(ent).and_then(|e| e.char.as_deref()).and_then(mount);
        let Some(s) = seat else {
            if old.is_some() {
                w.unseat(ent, Vec3::ZERO);
            }
            return false;
        };
        if old.is_none_or(|m| m.on != s.on) && w.mount(ent, s.on, 0.0).is_err() {
            return false;
        }
        let (side, off) = (if s.way & 1 > 0 { 1.0 } else { -1.0 }, s.way & 2 > 0);
        if off && old.is_some_and(|m| m.rate >= 0.0) {
            w.dismount(ent, 1.3, side);
        }
        let Some(m) = w.get_mut(ent).and_then(|e| e.char.as_mut()).and_then(|c| c.mount.as_mut()) else { return false };
        (m.k, m.rate, m.side) = (s.k.clamp(0.01, 1.0), if off { -1e-4 } else { 1e-4 }, side);
        m.reins = match s.way >> 2 {
            0 => Reins::Both,
            1 => Reins::Left,
            _ => Reins::None,
        };
        true
    }
}

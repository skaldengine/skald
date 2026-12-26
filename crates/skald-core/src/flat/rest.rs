use super::angle;
use crate::world::World;
use glam::Vec2;

impl World {
    pub(crate) fn rest2(&mut self, id: u32) {
        let (Some(p), Some(i)) = (&mut self.flat, self.entities.at(id)) else { return };
        let (e, off) = (&self.entities[i], !self.tree.is_active(id));
        if e.body2.as_ref().is_none_or(|b| b.on == (b.wish && !off)) {
            return;
        }
        let e = &mut self.entities[i];
        let (at, turn) = (e.pos.truncate(), angle(e.rot));
        let Some(b) = &mut e.body2 else { return };
        b.on = !off;
        b.mover.iter_mut().for_each(|m| m.vel = Vec2::ZERO);
        p.space.rest(id, off, at, turn);
    }
}

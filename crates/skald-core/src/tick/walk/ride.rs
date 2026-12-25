use crate::{
    phys::Moved,
    world::{CHAR, World},
};
use glam::{Quat, Vec3};

const JUMP: f32 = 2.0;

impl World {
    pub(in crate::tick) fn ride(&mut self) {
        self.track_colliders();
        let mut moved = self.phys.moved();
        moved.extend_from_slice(self.phys.rolled());
        moved.sort_by_key(|m| m.id);
        let dt = self.dt.max(1e-3);
        let mut k = 0;
        while let Some(i) = self.entities.next(k, CHAR) {
            k = i + 1;
            let e = &mut self.entities[i];
            let (e_id, scale) = (e.id, e.scale.x);
            let Some(c) = e.char.as_mut().filter(|c| c.anim.rig.free.is_none()) else { continue };
            c.stance.ride = Vec3::ZERO;
            let on = c.stance.on;
            if on == 0 || on == e_id {
                continue;
            }
            let m = moved.get(moved.partition_point(|m| m.id < on)).filter(|m| m.id == on).copied();
            let Some(m) = m.or_else(|| self.phys.belt(on)) else { continue };
            let to = m.carry(e.pos);
            if to.distance(e.pos) > JUMP {
                continue;
            }
            let turn = m.turn();
            let b = c.build(e_id, scale);
            let at = if c.solid { self.phys.slide(&b, e.pos, to - e.pos) } else { to };
            let at = Vec3::new(at.x, to.y, at.z);
            c.stance.ride = ((at - e.pos) / dt).clamp_length_max(15.0);
            c.stance.shift(at - e.pos);
            c.anim.ride(&|p| m.carry(p), turn);
            c.yaw += turn;
            c.vel = Quat::from_rotation_y(turn.to_radians()) * c.vel;
            e.pos = at;
        }
        if !moved.is_empty() {
            self.shove();
        }
    }
    fn shove(&mut self) {
        let by = self.phys.pushers();
        let mut k = 0;
        while let Some(i) = self.entities.next(k, CHAR) {
            k = i + 1;
            let e = &mut self.entities[i];
            let (id, scale) = (e.id, e.scale.x);
            let Some(c) = e.char.as_ref().filter(|c| c.solid && c.anim.rig.free.is_none()) else { continue };
            if c.travel.as_ref().is_some_and(|t| t.attached() && !t.afloat()) {
                continue;
            }
            let b = c.build(id, scale);
            let out = self.phys.shove(&b, e.pos, &by);
            if out != Vec3::ZERO {
                e.pos = self.phys.slide(&b, e.pos, out);
            }
        }
    }
}
impl Moved {
    pub fn carry(&self, p: Vec3) -> Vec3 {
        let (from, to) = (self.from, self.to);
        to.0 + to.1 * (from.1.inverse() * (p - from.0))
    }
    pub fn spin(&self) -> Quat {
        self.to.1 * self.from.1.inverse()
    }
    pub fn turn(&self) -> f32 {
        let q = self.spin();
        let a = (2.0 * q.y.atan2(q.w)).to_degrees();
        (a + 180.0).rem_euclid(360.0) - 180.0
    }
}

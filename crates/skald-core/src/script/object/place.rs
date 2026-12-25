use crate::{
    scene::object::Place,
    world::{AttachTo, Stage, World},
};
use glam::{EulerRot, Quat, Vec3};

pub(in crate::script) fn turned(rot: Quat, yaw: f32) -> Quat {
    let (_, x, z) = rot.to_euler(EulerRot::YXZ);
    Quat::from_euler(EulerRot::YXZ, yaw.to_radians(), x, z)
}
pub(in crate::script) fn yaw_of(rot: Quat) -> f32 {
    rot.to_euler(EulerRot::YXZ).0.to_degrees()
}
impl World {
    pub fn local_place(&self, id: u32) -> Place {
        let (link, own) = (self.tree.link(id), Stage::place(&self.entities, id));
        match link.parent {
            Some(up) if link.socket.is_root() && self.entities.is_free(id) => {
                own.seen_from(Stage::place(&self.entities, up))
            }
            Some(_) => link.local,
            None => own,
        }
    }
    pub fn change_local(&mut self, id: u32, f: impl FnOnce(&mut Place)) {
        let mut place = self.local_place(id);
        f(&mut place);
        match self.tree.parent(id) {
            Some(_) => self.place_locally(id, place),
            None => self.entities.put(id, place),
        }
    }
    pub fn change_place(&mut self, id: u32, f: impl FnOnce(&mut Place)) {
        let mut place = Stage::place(&self.entities, id);
        f(&mut place);
        match self.tree.parent(id) {
            Some(_) => self.place_object(id, place),
            None => self.entities.put(id, place),
        }
    }
    pub(in crate::script) fn hang_at(&mut self, id: u32, up: Option<u32>, at: Option<Place>) -> anyhow::Result<()> {
        match at {
            Some(place) => self.hang_below(id, up, place, AttachTo::Root)?,
            None => self.hang_in_place(id, up)?,
        }
        self.renew_names(id);
        Ok(())
    }
    pub(in crate::script) fn yaw_above(&self, id: u32) -> f32 {
        self.tree.parent(id).and_then(|up| self.get(up)).map_or(0.0, |e| yaw_of(e.rot))
    }
    pub(in crate::script) fn in_order(&self, ids: &[u32]) -> Vec<u32> {
        let wanted: std::collections::HashSet<u32> = ids.iter().copied().collect();
        let top = |id: u32| self.tree.above(id).last().unwrap_or(id);
        let tops: std::collections::BTreeSet<u32> = ids.iter().map(|id| top(*id)).collect();
        tops.into_iter().flat_map(|id| self.tree.stretch(id)).filter(|id| wanted.contains(id)).collect()
    }
}
pub(in crate::script) fn at(pos: Vec3, turn: Option<Vec3>, scale: Option<f32>) -> Place {
    let rot = turn.map_or(Quat::IDENTITY, |r| crate::scene::quat_deg(r.to_array()));
    Place { pos, rot, scale: Vec3::splat(scale.unwrap_or(1.0)) }
}

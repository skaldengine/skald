use crate::{
    scene::object::{Place, closest},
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
    pub(in crate::script) fn hang_at(
        &mut self,
        id: u32,
        up: Option<u32>,
        at: Option<Place>,
        bone: Option<&str>,
    ) -> anyhow::Result<()> {
        let socket = match (up, bone) {
            (Some(up), Some(bone)) => socket(self, up, bone)?,
            _ => AttachTo::Root,
        };
        match at.or((!socket.is_root()).then(Place::default)) {
            Some(place) => self.hang_below(id, up, place, socket)?,
            None => self.hang_in_place(id, up)?,
        }
        self.renew_names(id);
        Ok(())
    }
    pub(in crate::script) fn carrier(&self, up: u32, to: AttachTo) -> Place {
        self.entities.socket(up, to)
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
pub(in crate::script) fn euler(rot: Quat) -> [f32; 3] {
    let (y, x, z) = rot.to_euler(EulerRot::YXZ);
    [y, x, z].map(f32::to_degrees)
}
pub(in crate::script) fn roll_of(rot: Quat) -> f32 {
    let (ahead, up) = (rot * Vec3::NEG_Z, rot * Vec3::Y);
    let level = if ahead.x.hypot(ahead.z) < 1e-5 { Vec3::Z * ahead.y.signum() } else { Vec3::Y };
    let level = level.reject_from(ahead).normalize_or(up);
    level.cross(up).dot(ahead).atan2(level.dot(up)).to_degrees()
}
pub(in crate::script) fn socket(w: &World, up: u32, name: &str) -> anyhow::Result<AttachTo> {
    let Some(c) = w.get(up).and_then(|e| e.char.as_ref()) else {
        anyhow::bail!("at = '{name}' needs a figure above, but {} is none", w.said(up))
    };
    Ok(match name {
        "hand_r" | "weapon" => AttachTo::Hand(1),
        "hand_l" => AttachTo::Hand(0),
        _ => match c.anim.rig.bone(name) {
            Some(bone) => AttachTo::Bone(bone),
            None => {
                let near = closest(name, c.anim.rig.names.iter().map(|n| &**n));
                let near = near.map(|n| format!(", did you mean '{n}'?")).unwrap_or_default();
                anyhow::bail!("{} has no bone '{name}'{near}", w.said(up))
            }
        },
    })
}
pub(in crate::script) fn at(pos: Vec3, turn: Option<Vec3>, scale: Option<f32>) -> Place {
    let rot = turn.map_or(Quat::IDENTITY, |r| crate::scene::quat_deg(r.to_array()));
    Place { pos, rot, scale: Vec3::splat(scale.unwrap_or(1.0)) }
}

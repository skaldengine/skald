use super::{Keep, lost::Lost};
use crate::{
    pose,
    tree::objects::live::{from, last, prefab, title},
};
use skald_core::{
    scene::{
        EntityDesc, Scale,
        object::{self, Components, Place},
    },
    script::Told,
    world::{AttachTo, Link, World},
};
use skald_edit::{Value, json};
use std::collections::BTreeMap;

pub struct Look<'a> {
    pub known: &'a Components,
    pub told: BTreeMap<u32, Told>,
    pub lost: Lost,
}

pub fn stands(d: &EntityDesc, with: &mut Value) {
    with["pos"] = pose::round(d.pos, 1000.0);
    let turn = d.rot.into();
    if d.quat().angle_between(glam::Quat::IDENTITY) > 2e-4 {
        with["rot"] = pose::round(turn, 100.0);
    }
    let scale = d.scale.vec();
    if !scale.abs_diff_eq(glam::Vec3::ONE, 1e-4) {
        let all = pose::round(scale, 1000.0);
        with["scale"] = if all[0] == all[1] && all[1] == all[2] { all[0].clone() } else { all };
    }
}
fn socket(w: &World, link: &Link) -> Option<String> {
    match link.socket {
        AttachTo::Hand(k) => Some(["hand_l", "hand_r"].get(k)?.to_string()),
        AttachTo::Bone(k) => w.get(link.parent?)?.char.as_ref()?.anim.rig.names.get(k).cloned(),
        _ => None,
    }
}
pub fn hang(d: &mut EntityDesc, local: Place) {
    let (yaw, pitch, roll) = local.rot.to_euler(glam::EulerRot::YXZ);
    d.pos = local.pos;
    d.rot = [yaw, pitch, roll].map(f32::to_degrees);
    d.scale = Scale::Each(local.scale.into());
}
pub fn aim_from(d: &mut EntityDesc, up: Place) {
    d.aims().for_each(|at| *at = (Place::at(*at).seen_from(up).pos * 1000.0).round() / 1000.0);
}

impl<'a> Look<'a> {
    pub fn new(known: &'a Components, told: BTreeMap<u32, Told>) -> Self {
        Self { known, told, lost: Lost::default() }
    }
    pub fn desc(&mut self, w: &World, id: u32) -> Option<EntityDesc> {
        let mut d = w.desc_of(id)?;
        self.lost.old |= !d.parts.is_empty();
        if let Some(told) = self.told.get(&id) {
            d.components = told.components.clone();
            self.lost.variables.extend(told.variables.iter().cloned());
            self.lost.values.extend(told.lost.iter().cloned());
        }
        Some(d)
    }
    fn joints(&mut self, w: &World, ids: &[u32], is_prefab: bool) {
        let ends = ids.iter().flat_map(|id| w.phys.tied_to(*id));
        let foreign = ends.filter(|end| !is_prefab || *end != 0 && !ids.contains(end));
        self.lost.joints.extend(foreign.map(|end| w.get(end).map_or("the world".into(), title)));
    }
    pub fn at(&mut self, w: &World, id: u32, inside: bool) -> Option<Keep> {
        let mut d = self.desc(w, id)?;
        let link = w.tree.link(id);
        if inside {
            hang(&mut d, link.local);
            link.parent.into_iter().for_each(|up| aim_from(&mut d, w.place_now(up)));
        }
        let prefab = prefab(w, id).map(String::from);
        let mut with = match &prefab {
            Some(name) => self.root(w, &d, name),
            None => Value::Object(object::written(&d, self.known)),
        };
        stands(&d, &mut with);
        if let Some(socket) = socket(w, &link).filter(|_| inside) {
            with["at"] = socket.into();
        }
        if !link.active {
            with["active"] = false.into();
        }
        let is_part = |c: &u32| prefab.as_deref().is_some_and(|name| from(w, *c) == Some(name));
        let (mut ids, mut next) = (vec![id], 0);
        while let Some(at) = ids.get(next).copied() {
            ids.extend(w.tree.children(at).iter().filter(|c| is_part(c)));
            next += 1;
        }
        self.joints(w, &ids, prefab.is_some());
        let (parts, gone, paths) = match &prefab {
            Some(name) => self.parts(w, name, &ids),
            None => Default::default(),
        };
        let mut below = vec![];
        for up in &ids {
            let path = paths.get(up).cloned().unwrap_or_default();
            for child in w.tree.children(*up).iter().filter(|c| !is_part(c)) {
                below.extend(self.at(w, *child, true).map(|keep| (path.clone(), keep)));
            }
        }
        let name = last(&d.name).split('#').next().filter(|n| !n.is_empty());
        let name = name.or(prefab.as_deref()).unwrap_or(&d.model).to_string();
        Some(Keep { name, prefab, with, ids, parts, gone, below })
    }
    fn root(&self, w: &World, d: &EntityDesc, name: &str) -> Value {
        let root = self.original(w, name, 0).filter(|e| e.hang.as_ref().is_some_and(|h| h.is_root));
        root.map_or_else(|| json!({}), |root| Value::Object(object::changed(d, &root, self.known)))
    }
}

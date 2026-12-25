use super::{AttachTo, World, tree::Stage, yard::Cart};
use crate::{
    phys::Pedals,
    scene::{EntityDesc, Hang, SceneDesc, VehicleDesc, object::Place, quat_deg},
};
use anyhow::{Context, Result, ensure};
use glam::Vec3;

const NEAR: f32 = 1e-3;

impl World {
    pub(crate) fn hang_objects(&mut self, list: &[EntityDesc], ids: &[Option<u32>]) -> Result<()> {
        let mut done = Ok(());
        for (d, id) in list.iter().zip(ids) {
            let Some(id) = *id else { continue };
            let one = self.hang_object(d, id, ids).with_context(|| {
                let at = d.origin.as_ref().map(|o| o.to_string()).unwrap_or_default();
                format!("{at}, object '{}'", d.name)
            });
            done = done.and(one);
        }
        done
    }
    fn hang_object(&mut self, d: &EntityDesc, id: u32, ids: &[Option<u32>]) -> Result<()> {
        let link = self.tree.link(id);
        let active = d.hang.as_ref().is_none_or(|h| h.active);
        if link.active != active {
            self.tree.switch(id, active);
        }
        let Some((h, up)) = d.hang.as_ref().and_then(|h| Some((h, h.parent?))) else {
            return if link.parent.is_some() { self.hang_in_place(id, None) } else { Ok(()) };
        };
        let Some(up) = ids.get(up).copied().flatten() else { return Ok(()) };
        let (socket, mut local) = self.socket_of(up, h)?;
        if socket.is_root() {
            let (carrier, own) = (Stage::place(&self.entities, up), Stage::place(&self.entities, id));
            if !carrier.below(local).is_near(own, NEAR) {
                local = own.seen_from(carrier);
            }
        }
        if link.parent == Some(up) && link.socket == socket && link.local.is_near(local, NEAR) {
            return Ok(());
        }
        self.hang_below(id, Some(up), local, socket)
    }
    fn socket_of(&self, up: u32, h: &Hang) -> Result<(AttachTo, Place)> {
        let Some(name) = &h.socket else { return Ok((AttachTo::Root, h.local)) };
        let c = self.get(up).and_then(|e| e.char.as_ref());
        let c = c.context("at needs a figure directly above it, but its parent has no character")?;
        Ok(match name.as_str() {
            "hand_r" => (AttachTo::Hand(1), h.local),
            "hand_l" => (AttachTo::Hand(0), h.local),
            "weapon" => {
                let w = c.desc.weapon.as_ref();
                let w =
                    w.with_context(|| format!("characters/{}.toml has no [weapon], use at = \"hand_r\"", c.name))?;
                let grip = Place { pos: w.offset, rot: quat_deg(w.rot), scale: Vec3::splat(w.scale) };
                (AttachTo::Hand(1), grip.below(h.local))
            }
            bone => {
                let found = c.anim.rig.bone(bone);
                let found = found.with_context(|| format!("the figure '{}' has no bone '{bone}'", c.name))?;
                (AttachTo::Bone(found), h.local)
            }
        })
    }
    pub(super) fn vehicle_of_objects(&mut self, desc: VehicleDesc) -> Result<u32> {
        let id = self.end(&desc.body)?.id;
        let wheels = desc.wheel.iter().map(|w| Ok(self.end(&w.on)?.id)).collect::<Result<Vec<u32>>>()?;
        let scale = self.get(id).context("this object no longer exists")?.scale.x;
        let ready = !self.tree.is_active(id) || self.phys.add_cart(id, &desc, scale);
        ensure!(ready, "'{}' has a vehicle, but it needs a body and a collider to drive", desc.body);
        self.yard.carts.push(Cart { id, desc, wheels, pedals: Pedals::default(), speed: 0.0 });
        Ok(id)
    }
    pub(super) fn remove_objects(&mut self, ids: &[u32]) {
        for id in ids {
            for child in self.tree.children(*id).to_vec() {
                if !ids.contains(&child) && self.get(child).is_some() {
                    let _ = self.hang_in_place(child, None);
                }
            }
        }
        self.remove_all(ids);
    }
    pub(super) fn drop_vehicles(&mut self, s: &SceneDesc) {
        let kept: Vec<u32> = s.vehicle.iter().filter_map(|d| self.end(&d.body).ok()).map(|e| e.id).collect();
        self.yard.carts.retain(|c| !c.is_of_objects() || kept.contains(&c.id));
    }
}
impl Cart {
    pub fn is_of_objects(&self) -> bool {
        self.desc.wheel.iter().any(|w| !w.on.is_empty())
    }
    pub fn made(&self) -> Vec<u32> {
        if self.is_of_objects() { vec![] } else { self.wheels.clone() }
    }
}

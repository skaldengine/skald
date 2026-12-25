//! Karren der Welt (`[[vehicle]]`): Räder sind eigene Dinge, die ihrem Wagen folgen.
use crate::{
    phys::Pedals,
    scene::{ColliderDesc, EntityDesc, Scale, VehicleDesc, WheelDesc, object::Place},
    world::World,
};
use anyhow::{Context, Result, ensure};
use glam::{Quat, Vec3};

#[derive(Clone)]
pub struct Cart {
    pub id: u32,
    pub desc: VehicleDesc,
    pub wheels: Vec<u32>,
    pub rest: Vec<Quat>,
    pub pedals: Pedals,
    /// Nach vorne, m/s
    pub speed: f32,
}

impl World {
    pub fn vehicle(&mut self, desc: VehicleDesc) -> Result<u32> {
        desc.check()?;
        if desc.wheel.iter().any(|w| !w.on.is_empty()) {
            return self.vehicle_of_objects(desc);
        }
        let id = self.end(&desc.body)?.id;
        let e = self.get(id).context("the entity no longer exists")?;
        let (scale, at) = (e.scale.x, e.xform());
        ensure!(self.phys.add_cart(id, &desc, scale), "'{}' needs a collider and a mass to drive", desc.body);
        let mut wheels = vec![];
        for w in &desc.wheel {
            wheels.push(self.spawn(&EntityDesc {
                origin: desc.origin.clone(),
                model: w.model.clone(),
                pos: at.transform_point3(w.at),
                scale: Scale::One(scale),
                ..Default::default()
            })?);
        }
        let rest = desc.wheel.iter().map(|w| Quat::from_rotation_y(w.turn.to_radians())).collect();
        self.yard.carts.push(Cart { id, desc, wheels, rest, pedals: Pedals::default(), speed: 0.0 });
        Ok(id)
    }
    pub fn vehicle_below(&mut self, id: u32, mut desc: VehicleDesc, wheels: &[(u32, WheelDesc)]) -> Result<()> {
        let e = self.get(id).context("this object no longer exists")?;
        let (name, scale) = (e.called().to_string(), e.scale.x);
        let ways: Vec<Place> = wheels.iter().map(|w| self.way_down(id, w.0)).collect();
        desc.wheel = wheels.iter().zip(&ways).map(|(w, way)| WheelDesc { at: way.pos, ..w.1.clone() }).collect();
        (desc.name, desc.body) = (name.clone(), format!("#{id}"));
        desc.check()?;
        let ready = !self.tree.is_active(id) || self.phys.add_cart(id, &desc, scale);
        ensure!(ready, "'{name}' has a vehicle, but it needs a body and a collider to drive");
        let (wheels, rest) = wheels.iter().zip(ways).map(|(w, way)| (w.0, way.rot)).unzip();
        self.yard.carts.push(Cart { id, desc, wheels, rest, pedals: Pedals::default(), speed: 0.0 });
        self.seat_below(id)
    }
    pub(in crate::world) fn is_wheel(&self, id: u32) -> bool {
        self.tree.parent(id).is_some() && self.yard.carts.iter().any(|c| c.wheels.contains(&id))
    }
    pub(in crate::world) fn start_carts(&mut self) {
        for c in &self.yard.carts {
            if let Some(i) = self.entities.at(c.id)
                && self.tree.is_active(c.id)
                && self.phys.cart(c.id).is_none()
            {
                self.phys.add_cart(c.id, &c.desc, self.entities[i].scale.x);
            }
        }
    }
    pub(super) fn drive_carts(&mut self) {
        let dt = self.dt.max(1e-4);
        for c in &self.yard.carts {
            self.phys.drive_cart(c.id, &c.desc, c.pedals, dt);
        }
    }
    /// Räder an ihren Platz. Von einem zerbrochenen Wagen rollen sie davon.
    pub(super) fn place_wheels(&mut self) {
        if self.yard.carts.iter().any(|c| c.wheels.iter().any(|w| self.tree.parent(*w).is_some())) {
            self.settle();
        }
        let mut lost = vec![];
        let mut carts = std::mem::take(&mut self.yard.carts);
        for c in &mut carts {
            if !self.tree.is_active(c.id) {
                continue;
            }
            let Some((at, speed)) = self.phys.cart(c.id) else {
                lost.push(c.id);
                continue;
            };
            c.speed = speed;
            let below = self.phys.cart_below(c.id);
            let body = self.get(c.id).map_or_else(Place::default, |e| Place { scale: Vec3::ONE, ..e.world_place() });
            for (((w, (pos, q)), way), rest) in c.wheels.iter().zip(at).zip(below).zip(&c.rest) {
                let hangs = self.tree.parent(*w).is_some();
                let Some(e) = self.get_mut(*w) else { continue };
                if hangs {
                    let way = Place { pos: way.0, rot: way.1 * *rest, scale: e.scale };
                    self.place_object(*w, body.below(way));
                } else {
                    (e.pos, e.rot) = (pos, q * *rest);
                }
            }
        }
        self.yard.carts = carts;
        for id in lost {
            let k = self.yard.carts.iter().position(|c| c.id == id).unwrap();
            let c = self.yard.carts.remove(k);
            for (w, d) in c.wheels.iter().zip(&c.desc.wheel) {
                // Nach dem Laden liegen sie schon irgendwo
                let hangs = self.tree.parent(*w).is_some();
                if self.get(*w).is_none_or(|e| e.body.is_some() && !hangs) {
                    continue;
                }
                let ball = ColliderDesc { shape: "sphere".into(), size: vec![d.radius * 0.9], ..Default::default() };
                let _ = self.loosen(*w, ball, 18.0);
                self.phys.impulse(*w, Vec3::Y * 1.5, Vec3::ZERO);
            }
        }
    }
}

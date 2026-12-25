//! Karren der Welt (`[[vehicle]]`): Räder sind eigene Dinge, die ihrem Wagen folgen.
use crate::{
    phys::Pedals,
    scene::{ColliderDesc, EntityDesc, Scale, VehicleDesc},
    world::World,
};
use anyhow::{Context, Result, ensure};
use glam::{Quat, Vec3};

#[derive(Clone)]
pub struct Cart {
    pub id: u32,
    pub desc: VehicleDesc,
    pub wheels: Vec<u32>,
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
        self.yard.carts.push(Cart { id, desc, wheels, pedals: Pedals::default(), speed: 0.0 });
        Ok(id)
    }
    pub(super) fn drive_carts(&mut self) {
        let dt = self.dt.max(1e-4);
        for c in &self.yard.carts {
            self.phys.drive_cart(c.id, &c.desc, c.pedals, dt);
        }
    }
    /// Räder an ihren Platz. Von einem zerbrochenen Wagen rollen sie davon.
    pub(super) fn place_wheels(&mut self) {
        let mut lost = vec![];
        for c in &mut self.yard.carts {
            let Some((at, speed)) = self.phys.cart(c.id) else {
                lost.push(c.id);
                continue;
            };
            c.speed = speed;
            for ((w, (p, q)), d) in c.wheels.iter().zip(at).zip(&c.desc.wheel) {
                if let Some(i) = self.entities.at(*w) {
                    let e = &mut self.entities[i];
                    (e.pos, e.rot) = (p, q * Quat::from_rotation_y(d.turn.to_radians()));
                }
            }
        }
        for id in lost {
            let k = self.yard.carts.iter().position(|c| c.id == id).unwrap();
            let c = self.yard.carts.remove(k);
            for (w, d) in c.wheels.iter().zip(&c.desc.wheel) {
                // Nach dem Laden liegen sie schon irgendwo
                if self.get(*w).is_none_or(|e| e.body.is_some()) {
                    continue;
                }
                let ball = ColliderDesc { shape: "sphere".into(), size: vec![d.radius * 0.9], ..Default::default() };
                let _ = self.loosen(*w, ball, 18.0);
                self.phys.impulse(*w, Vec3::Y * 1.5, Vec3::ZERO);
            }
        }
    }
}

//! Karren (`[[vehicle]]`): Räder als Sehstrahlen unter einem losen Körper. Autos mit Reifen, Motor und Getriebe sind
//! etwas anderes, siehe `car.rs`.
use super::{Phys, g, layer::*, v};
use crate::scene::VehicleDesc;
use glam::{Quat, Vec3};
use rapier3d::{
    control::{DynamicRayCastVehicleController, WheelTuning},
    prelude::*,
};
use std::f32::consts::TAU;

#[derive(Clone)]
pub(super) struct Cart {
    id: u32,
    pub(super) ctl: DynamicRayCastVehicleController,
}
/// Was der Fahrer will: Gas −1 bis 1, Lenkung −1 (links) bis 1, Bremse 0 bis 1
#[derive(Clone, Copy, Debug, Default)]
pub struct Pedals {
    pub drive: f32,
    pub steer: f32,
    pub brake: f32,
}

impl Phys {
    /// Dem losen Körper `id` Räder geben
    pub fn add_cart(&mut self, id: u32, d: &VehicleDesc, scale: f32) -> bool {
        self.sweep_carts();
        let Some(h) = self.bodies.get(&id) else { return false };
        let mut ctl = DynamicRayCastVehicleController::new(*h);
        ctl.index_forward_axis = 2;
        let soft = 2.0 * d.stiffness.sqrt() * d.damping;
        let tune = WheelTuning {
            suspension_stiffness: d.stiffness,
            suspension_compression: soft * 0.8,
            suspension_damping: soft,
            max_suspension_travel: d.travel * scale + 0.1,
            side_friction_stiffness: 1.0,
            friction_slip: d.grip,
            max_suspension_force: 1e6,
        };
        for w in &d.wheel {
            // `at` gilt für den stehenden Wagen, dessen Gewicht die Federn schon ein Stück zusammendrückt
            let sag = 9.81 / (d.stiffness * d.wheel.len() as f32);
            let top = w.at * scale + Vec3::Y * d.travel * scale;
            let rest = d.travel * scale + sag;
            ctl.add_wheel(v(top), v(Vec3::NEG_Y), v(Vec3::X), rest, w.radius * scale, &tune);
        }
        self.carts.push(Cart { id, ctl });
        true
    }
    /// Vor dem Rechenschritt: Federn und Reibung wirken lassen
    pub fn drive_cart(&mut self, id: u32, d: &VehicleDesc, p: Pedals, dt: f32) {
        let Some(c) = self.carts.iter_mut().find(|c| c.id == id) else { return };
        let driven = d.wheel.iter().filter(|w| w.drive).count().max(1) as f32;
        let weight = self.w.bodies.get(c.ctl.chassis).map_or(0.0, |b| b.mass() * 9.81);
        for (w, m) in c.ctl.wheels_mut().iter_mut().zip(&d.wheel) {
            w.steering = if m.steer { -(p.steer.clamp(-1.0, 1.0) * d.angle).to_radians() } else { 0.0 };
            w.engine_force = if m.drive { p.drive.clamp(-1.0, 1.0) * d.power / driven } else { 0.0 };
            w.brake = (p.brake.clamp(0.0, 1.0) * d.brake + d.roll * weight) / d.wheel.len() as f32 * dt;
        }
        // Räder rollen über alles, was Figuren trägt, aber nicht über den eigenen Wagen und nicht über Splitter
        let on = InteractionGroups::new(RAY, FIXED | SOIL | LOOSE | CAR, InteractionTestMode::And);
        let not = QueryFilter::default().exclude_rigid_body(c.ctl.chassis).groups(on);
        let w = &mut self.w;
        if p.drive != 0.0
            && let Some(b) = w.bodies.get_mut(c.ctl.chassis)
        {
            b.wake_up(true);
        }
        // Federn stießen auch einen Schlafenden an, und niemand hielte dagegen
        if w.bodies.get(c.ctl.chassis).is_none_or(|b| b.is_sleeping()) {
            return;
        }
        let q = w.narrow_phase.query_dispatcher();
        c.ctl.update_vehicle(dt, w.broad_phase.as_query_pipeline_mut(q, &mut w.bodies, &mut w.colliders, not));
    }
    /// Lage jedes Rads in der Welt, dazu die Geschwindigkeit nach vorne. `None`: Den Wagen gibt es nicht mehr
    pub fn cart(&self, id: u32) -> Option<(Vec<(Vec3, Quat)>, f32)> {
        let c = self.carts.iter().find(|c| c.id == id)?;
        let b = self.w.bodies.get(c.ctl.chassis)?;
        let r = b.rotation();
        let q = Quat::from_xyzw(r.x, r.y, r.z, r.w);
        let at = c.ctl.wheels().iter().map(|w| {
            let turn = Quat::from_rotation_y(w.steering) * Quat::from_rotation_x(-w.rotation % TAU);
            (g(w.center()), q * turn)
        });
        Some((at.collect(), g(b.linvel()).dot(q * Vec3::NEG_Z)))
    }
    pub fn drop_cart(&mut self, id: u32) {
        self.carts.retain(|c| c.id != id);
    }
    pub fn cart_below(&self, id: u32) -> Vec<(Vec3, Quat)> {
        let c = self.carts.iter().find(|c| c.id == id);
        let at = c.into_iter().flat_map(|c| c.ctl.wheels()).map(|w| {
            let down = w.direction_cs * w.raycast_info().suspension_length;
            let turn = Quat::from_rotation_y(w.steering) * Quat::from_rotation_x(-w.rotation % TAU);
            (g(w.chassis_connection_point_cs + down), turn)
        });
        at.collect()
    }
    pub(super) fn sweep_carts(&mut self) {
        let b = &self.w.bodies;
        self.carts.retain(|c| b.contains(c.ctl.chassis));
    }
}

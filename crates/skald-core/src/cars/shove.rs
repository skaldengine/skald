use super::Garage;
use crate::{phys::sound, world::World};
use glam::Vec3;
use skald_drive::Car;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static TOLD: AtomicBool = AtomicBool::new(false);

impl Garage {
    fn shove(&mut self, id: u32, what: &str, all: &[Vec3], f: impl FnOnce(&mut Car)) {
        let Some(v) = self.cars.get_mut(&id).filter(|_| sound(what, id, all)) else { return };
        if v.led {
            if !TOLD.swap(true, Relaxed) {
                log::warn!(
                    "{what} the car #{id} does nothing, it follows a recording or the computer of another player"
                );
            }
            return;
        }
        v.wake();
        f(&mut v.car);
    }
}
impl World {
    fn rolling(&mut self, id: u32) -> Option<&mut Garage> {
        self.garage.as_deref_mut().filter(|g| g.cars.contains_key(&id))
    }
    pub fn motion(&self, id: u32) -> Option<(Vec3, Vec3, f32, bool)> {
        match self.garage.as_ref().and_then(|g| g.cars.get(&id)) {
            Some(v) => Some((v.car.s.vel, v.car.s.spin, v.make.desc.mass, v.is_waiting())),
            None => self.phys.motion(id),
        }
    }
    pub fn impulse(&mut self, id: u32, dv: Vec3, spin: Vec3) {
        match self.rolling(id) {
            Some(g) => g.shove(id, "a new speed of", &[dv, spin], |c| c.bump(dv, spin)),
            None => self.phys.impulse(id, dv, spin),
        }
    }
    pub fn kick(&mut self, id: u32, j: Vec3, at: Option<Vec3>) {
        match self.rolling(id) {
            Some(g) => g.shove(id, "a kick or force on", &[j, at.unwrap_or_default()], |c| c.kick(j, at)),
            None => self.phys.kick(id, j, at),
        }
    }
    pub fn twist(&mut self, id: u32, j: Vec3) {
        match self.rolling(id) {
            Some(g) => g.shove(id, "a torque on", &[j], |c| c.twist(j)),
            None => self.phys.twist(id, j),
        }
    }
}

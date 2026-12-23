//! Lenkrad, Mensch am Steuer und Leuchten: eigene Dinge, die am Auto hängen.
use crate::world::World;
use anyhow::Result;
use glam::{Quat, Vec3};
use skald_drive::{Car, CarDesc};

#[derive(Default, Clone, Debug)]
pub struct Cabin {
    wheel: u32,
    driver: u32,
    brake: u32,
    front: u32,
    reverse: u32,
    /// Die Kamera sitzt im Auto
    pub inside: bool,
    /// Licht an, 0 bis 1
    pub lights: f32,
    /// Glühfäden sind träge
    warm: f32,
}
impl Cabin {
    pub(super) fn models(d: &CarDesc) -> [&String; 5] {
        [&d.cabin.wheel, &d.cabin.driver, &d.lamps.brake, &d.lamps.front, &d.lamps.reverse]
    }
    pub(super) fn new(d: &CarDesc, mut spawn: impl FnMut(&str) -> Result<u32>) -> Result<Self> {
        let [wheel, driver, brake, front, reverse] = Self::models(d);
        Ok(Self {
            wheel: spawn(wheel)?,
            driver: spawn(driver)?,
            brake: spawn(brake)?,
            front: spawn(front)?,
            reverse: spawn(reverse)?,
            ..Default::default()
        })
    }
    pub fn things(&self) -> [u32; 5] {
        [self.wheel, self.driver, self.brake, self.front, self.reverse]
    }
    pub(super) fn show(&mut self, w: &mut World, d: &CarDesc, car: &Car, seen: bool, jumped: bool) {
        let (pos, rot) = (car.origin(), car.s.rot);
        let on = if car.pedals.brake > 0.02 && car.s.gear >= 0 { 1.0 } else { 0.0 };
        self.warm += (on - self.warm) * 0.45;
        let turn = car.s.steer / d.steering.lock.to_radians().max(0.01) * d.steering.turns * std::f32::consts::PI;
        let [calm, full] = d.lamps.glow;
        let ring = rot * Quat::from_rotation_x(-d.cabin.tilt.to_radians()) * Quat::from_rotation_z(-turn);
        let all = [
            (self.wheel, d.cabin.at, ring, seen, None),
            (self.driver, Vec3::ZERO, rot, seen && !self.inside, None),
            (self.brake, Vec3::ZERO, rot, seen, Some(self.warm * full + (1.0 - self.warm) * calm * self.lights)),
            (self.front, Vec3::ZERO, rot, seen, Some(self.lights)),
            (self.reverse, Vec3::ZERO, rot, seen, Some(if car.s.gear < 0 { 1.0 } else { 0.0 })),
        ];
        for (thing, at, turn, seen, glow) in all.into_iter().filter(|a| a.0 > 0) {
            let Some(e) = w.get_mut(thing) else { continue };
            (e.pos, e.rot, e.visible) = (pos + rot * at, turn, seen);
            glow.into_iter().for_each(|g| e.glow = g);
            if jumped {
                e.prev = e.xform();
            }
        }
    }
}

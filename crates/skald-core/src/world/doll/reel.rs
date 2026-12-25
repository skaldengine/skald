use super::{FallDesc, Fate};
use crate::world::{Char, World};
use glam::Vec3;

const LEAST: f32 = 0.25;
const MOST: f32 = 4.0;

impl World {
    pub fn stagger(&mut self, id: u32, impulse: Vec3, at: Vec3) -> bool {
        let Some(e) = self.get_mut(id) else { return false };
        let weight = e.scale.x.powi(3);
        let Some(c) = e.char.as_mut().filter(|c| !c.frozen && c.mount.is_none()) else { return false };
        if c.travel.as_ref().is_some_and(|t| t.attached()) {
            return false;
        }
        if c.doll.as_ref().is_some_and(|d| d.fate != Fate::Struck) {
            return false;
        }
        let r = &c.desc.ragdoll;
        let speed = impulse / (c.desc.weight * weight);
        if r.knock > 0.0 && speed.length() > r.knock {
            let d = FallDesc { impulse: Some(impulse), at: Some(at), ..Default::default() };
            return self.fall(id, &d).is_ok();
        }
        let push = Vec3::new(speed.x, 0.0, speed.z) * r.stagger;
        let hard = push.length();
        if hard < LEAST || !c.grounded {
            return false;
        }
        c.vel += push.clamp_length_max(MOST);
        c.reel = c.reel.max((0.2 + 0.25 * hard).min(1.1));
        false
    }
}
impl Char {
    pub fn wish(&self) -> Vec3 {
        match self.anim.rig.beast.as_ref().filter(|_| self.stance.float) {
            _ if self.kneels() => Vec3::ZERO,
            Some(p) => self.want.with_y(0.0).clamp_length_max(1.8 * p.h.sqrt()),
            None => self.want,
        }
    }
    pub fn grip(&self) -> f32 {
        let hold = if self.stance.float { 0.3 } else { 1.0 };
        self.accel * hold * (1.0 - 0.85 * (self.reel / 0.25).min(1.0))
    }
}

//! Wo Wagen und Räder stehen: hinstellen und die Lage jedes Rads.
use super::{Car, RPM};
use glam::{Quat, Vec2, Vec3};

impl Car {
    /// Woandershin stellen, mit diesem Tempo nach vorn. Reifen und Schäden bleiben, wie sie sind
    pub fn place(&mut self, pos: Vec3, rot: Quat, speed: f32) {
        let mid = self.desc.middle();
        let s = &mut self.s;
        (s.pos, s.rot) = ((pos + rot * mid).as_dvec3(), rot);
        (s.vel, s.spin) = (rot * Vec3::NEG_Z * speed, Vec3::ZERO);
        for (i, w) in s.wheels.iter_mut().enumerate() {
            let r = self.desc.axle(i).radius;
            (w.travel, w.rate, w.bend, w.spin, w.steer) = (0.0, 0.0, Vec2::ZERO, speed / r, 0.0);
        }
        (s.steer, s.air, s.hold, s.shift) = (0.0, 0.0, 0.0, 0.0);
        (s.lean, s.down, s.body) = (0.0, false, Vec3::ZERO);
        self.s.gear = self.gear_for(speed);
        self.s.next = self.s.gear;
        self.s.engine = (self.gearbox_speed().abs()).max(self.desc.engine.idle * RPM);
    }
    /// Lage eines Rads: Nabe und Drehung. Die Achse des Modells liegt entlang x, außen ist +x
    pub fn wheel_pose(&self, i: usize, turning: bool) -> (Vec3, Quat) {
        let w = &self.s.wheels[i];
        let mut hub = self.fixed.hub[i] + Vec3::Y * w.travel;
        // Zwei Hälften, die man als ein Rad sieht
        if self.desc.lean.is_some() {
            hub.x = 0.0;
        }
        let at = self.s.pos.as_vec3() + self.s.rot * hub;
        let mut q = self.s.rot * self.aim(i);
        if turning {
            q *= Quat::from_rotation_x(-w.turn);
        }
        if i.is_multiple_of(2) {
            q *= Quat::from_rotation_y(std::f32::consts::PI);
        }
        (at, q)
    }
    /// Drehung der Radachse gegen das Auto: Lenkung um die geneigte Lenkachse, Sturz
    pub(super) fn aim(&self, i: usize) -> Quat {
        let (a, w) = (self.desc.axle(i), &self.s.wheels[i]);
        let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
        // Beim Eintauchen kippt das Rad nach innen
        let lean = (a.camber.to_radians() - a.gain * w.travel / (a.track * 0.5)) * side;
        let king = if i < 2 { self.desc.steering.caster.to_radians() } else { 0.0 };
        let axis = Vec3::new(0.0, king.cos(), king.sin());
        Quat::from_axis_angle(axis, -w.steer) * Quat::from_rotation_z(-lean)
    }
}

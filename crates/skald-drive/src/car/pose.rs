use super::{Car, RPM};
use glam::{Quat, Vec2, Vec3};

impl Car {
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
    pub fn wheel_pose(&self, i: usize, turning: bool) -> (Vec3, Quat) {
        let w = &self.s.wheels[i];
        let mut hub = self.fixed.hub[i] + Vec3::Y * w.travel;
        if self.desc.lean.is_some() {
            hub.x = 0.0;
        }
        let at = self.s.pos.as_vec3() + self.s.rot * hub;
        let mut q = self.s.rot * self.aim(i);
        if turning {
            q *= Quat::from_rotation_x(-w.turn);
        }
        if i.is_multiple_of(2) && self.desc.axle(i).turns_over(turning) {
            q *= Quat::from_rotation_y(std::f32::consts::PI);
        }
        (at, q)
    }
    pub(super) fn aim(&self, i: usize) -> Quat {
        let (a, w) = (self.desc.axle(i), &self.s.wheels[i]);
        let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
        let lean = (a.camber.to_radians() - a.gain * w.travel / (a.track * 0.5)) * side;
        let king = if i < 2 { self.desc.steering.caster.to_radians() } else { 0.0 };
        let axis = Vec3::new(0.0, king.cos(), king.sin());
        Quat::from_axis_angle(axis, -w.steer) * Quat::from_rotation_z(-lean)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CarDesc;
    use std::sync::Arc;

    #[test]
    fn a_model_of_the_left_side_stands_as_it_is() {
        let of = |more: &str| {
            let text = format!("preset = 'gt'\n[front]\nwheel = 'w'\ncaliper = 'c'\n{more}");
            CarDesc::parse(&text, &|_| None).map(|(d, t)| Car::new(Arc::new(d), &t, Vec3::ZERO, Quat::IDENTITY))
        };
        let out = |c: &Car, i: usize, wheel: bool| (c.wheel_pose(i, wheel).1 * Vec3::X).x;
        let (plain, own) = (of("").unwrap(), of("wheel_left = 'l'\ncaliper_left = 'k'").unwrap());
        for wheel in [true, false] {
            assert!(out(&plain, 0, wheel) < -0.9 && out(&own, 0, wheel) > 0.9);
            assert!(out(&plain, 1, wheel) > 0.9 && out(&own, 1, wheel) > 0.9 && out(&own, 2, wheel) < -0.9);
        }
        let names = |c: &Car, left| [true, false].map(|wheel| c.desc.front.shown(wheel, left).clone());
        assert_eq!([names(&plain, true), names(&own, true), names(&own, false)], [["w", "c"], ["l", "k"], ["w", "c"]]);
        let lone = CarDesc::parse("preset = 'gt'\n[rear]\ncaliper_left = 'k'", &|_| None).unwrap_err();
        assert!(lone.to_string().contains("rear.caliper_left"), "{lone}");
        let bike = CarDesc::parse("preset = 'gt'\n[lean]\n[rear]\nwheel = 'w'\nwheel_left = 'l'", &|_| None);
        assert!(bike.unwrap_err().to_string().contains("[lean]"));
    }
}

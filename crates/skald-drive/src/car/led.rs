//! Ein Auto, das woanders fährt: Von hier kommen nur Ort und Drehung. Räder, Lenkung, Gang, Motor und Bremslicht werden
//! aus der Bewegung geraten, damit es aussieht und klingt wie das echte.
use super::{Car, RPM, WheelOut};
use crate::G;
use glam::{Quat, Vec3};

/// Weiter kommt kein Auto in einer Sekunde. Was mehr ist, war ein Sprung
const FAST: f32 = 130.0;

impl Car {
    /// `dt` Sekunden später steht es dort
    pub fn follow(&mut self, origin: Vec3, rot: Quat, dt: f32) {
        let way = origin - self.origin();
        if dt <= 0.0 || way.length() > FAST * dt + 1.0 {
            return self.place(origin, rot, 0.0);
        }
        let ease = 1.0 - (-dt / 0.1).exp();
        let (before, old) = (self.speed(), self.forward());
        self.shift_to(origin, rot);
        self.s.vel += (way / dt - self.s.vel) * ease;
        let (speed, pull) = (self.speed(), (self.speed() - before) / dt);
        // Aus dem Bogen folgt der Einschlag
        let turning = old.cross(self.forward()).y / dt;
        let base = self.fixed.hub[2].z - self.fixed.hub[0].z;
        let lock = self.desc.steering.lock.to_radians();
        let steer = if speed.abs() > 1.0 { (-turning * base / speed).atan().clamp(-lock, lock) } else { 0.0 };
        self.s.steer += (steer - self.s.steer) * ease;
        if let Some(l) = self.desc.lean {
            let side = (self.slant() / (l.most.to_radians() * 0.8)).clamp(-1.0, 1.0);
            self.s.body.x += (side - self.s.body.x) * ease;
        }
        for i in 0..4 {
            let r = self.desc.axle(i).radius;
            let steer = if i < 2 { self.s.steer } else { 0.0 };
            // Eine Kette lenkt nicht, sie läuft außen schneller
            let (steer, speed) = match self.desc.belts {
                Some(_) => (0.0, speed + turning * self.fixed.hub[i].x),
                None => (steer, speed),
            };
            let w = &mut self.s.wheels[i];
            (w.spin, w.steer, w.travel, w.rate) = (speed / r, steer, 0.0, 0.0);
            w.turn = (w.turn + w.spin * dt) % std::f32::consts::TAU;
        }
        let load = self.out.load;
        self.out.begin();
        self.s.since += dt;
        let gear = if speed < -0.5 { -1 } else { self.gear_for(speed.max(0.0)) };
        if gear != self.s.gear && self.s.since > 0.5 {
            (self.s.gear, self.s.next, self.s.since, self.out.shifted) = (gear, gear, 0.0, true);
        }
        let turn = self.gearbox_speed().abs().max(self.desc.engine.idle * RPM);
        self.s.engine += (turn - self.s.engine) * (1.0 - (-dt / 0.05).exp());
        // Gegen Luft und Rollen braucht es auch ohne Beschleunigung Gas
        let gas = (pull / 6.0 + speed.abs() / 90.0).clamp(0.0, 1.0);
        self.out.load = load + (gas - load) * ease;
        self.pedals.throttle += (gas - self.pedals.throttle) * ease;
        let brake = if pull < -2.5 && speed > 0.5 { (-pull / G).min(1.0) } else { 0.0 };
        self.pedals.brake += (brake - self.pedals.brake) * ease;
        (self.out.throttle, self.out.brake) = (self.pedals.throttle, self.pedals.brake);
        let up = rot * Vec3::Y;
        for i in 0..4 {
            let hub = self.wheel_pose(i, false).0;
            self.out.wheels[i] = WheelOut {
                touching: true,
                at: hub - up * self.desc.axle(i).radius,
                normal: up,
                load: self.desc.mass * G * 0.25,
                surface: self.out.wheels[i].surface,
                ..Default::default()
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CarDesc;
    use std::sync::Arc;

    /// Eine Linkskurve mit 20 m/s auf 40 m Radius: Räder rollen mit, gelenkt wird nach links
    #[test]
    fn a_led_car_looks_as_if_it_drove() {
        let (d, t) = CarDesc::preset("gt").unwrap();
        let mut c = Car::new(Arc::new(d), &t, Vec3::ZERO, Quat::IDENTITY);
        let (dt, speed, round) = (1.0 / 60.0, 20.0, 40.0);
        let (mut pos, mut yaw) = (Vec3::ZERO, 0.0f32);
        for _ in 0..120 {
            yaw += speed / round * dt;
            let rot = Quat::from_rotation_y(yaw);
            pos += rot * Vec3::NEG_Z * speed * dt;
            c.follow(pos, rot, dt);
        }
        assert!(c.origin().distance(pos) < 1e-3);
        assert!((c.speed() - speed).abs() < 0.5, "{}", c.speed());
        assert!((c.s.wheels[0].spin * c.desc.front.radius - speed).abs() < 0.5);
        let want = -(c.fixed.hub[2].z - c.fixed.hub[0].z) / round;
        assert!((c.s.steer - want).abs() < 0.01, "{} instead of {want}", c.s.steer);
        assert!(c.s.gear > 1 && c.rpm() < c.desc.engine.limit);
        c.follow(pos + Vec3::X * 500.0, Quat::IDENTITY, dt);
        assert!(c.speed().abs() < 1e-3);
    }
}

//! Ein Auto in einem Augenblick: klein genug, um ein ganzes Feld ein Rennen lang mitzuschreiben, genau genug, um es
//! danach aus der Nähe zu zeigen. Gerechnet wird beim Zeigen nichts, alles stammt vom Band.
use super::{Car, RPM};
use crate::G;
use glam::{Quat, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    /// Schwerpunkt
    pos: Vec3,
    rot: [i16; 4],
    vel: [i16; 3],
    steer: i16,
    rpm: u16,
    throttle: u8,
    brake: u8,
    gear: i8,
    wheels: [Roll; 4],
}
#[derive(Clone, Copy, Debug)]
struct Roll {
    spin: i16,
    travel: i8,
    slip: u8,
    slide: u8,
    surface: u8,
    wet: u8,
    touching: bool,
}
/// Schritte je Einheit
const TURN: f32 = 32767.0;
const VEL: f32 = 200.0;
const STEER: f32 = 20000.0;
const SPIN: f32 = 50.0;
const TRAVEL: f32 = 500.0;
const SLIP: f32 = 64.0;
const SLIDE: f32 = 6.0;

fn mix(a: f32, b: f32, x: f32) -> f32 {
    a + (b - a) * x
}
impl Shot {
    pub fn of(c: &Car) -> Self {
        // `as` hält an den Grenzen an
        let wheel = |i: usize| {
            let (w, o) = (&c.s.wheels[i], &c.out.wheels[i]);
            Roll {
                spin: (w.spin * SPIN) as i16,
                travel: (w.travel * TRAVEL) as i8,
                slip: (o.slip * SLIP) as u8,
                slide: (o.slide * SLIDE) as u8,
                surface: o.surface,
                wet: (o.wet * SLIP) as u8,
                touching: o.touching,
            }
        };
        Self {
            pos: c.s.pos.as_vec3(),
            rot: c.s.rot.to_array().map(|v| (v * TURN) as i16),
            vel: c.s.vel.to_array().map(|v| (v * VEL) as i16),
            steer: (c.s.steer * STEER) as i16,
            rpm: c.rpm() as u16,
            throttle: (c.out.throttle * 255.0) as u8,
            brake: (c.out.brake * 255.0) as u8,
            gear: c.s.gear as i8,
            wheels: [0, 1, 2, 3].map(wheel),
        }
    }
    fn rot(&self) -> Quat {
        Quat::from_array(self.rot.map(|v| v as f32)).normalize()
    }
    fn vel(&self) -> Vec3 {
        Vec3::from_array(self.vel.map(|v| v as f32)) / VEL
    }
}
impl Car {
    /// So aussehen wie zwischen `a` und `b`, die `gap` Sekunden auseinanderliegen. `dt`: So viel lief das Band weiter
    pub fn act(&mut self, a: &Shot, b: &Shot, x: f32, gap: f32, dt: f32) {
        // Dazwischen umgesetzt: ohne Weg von hier nach dort
        let jump = a.pos.distance(b.pos) > 130.0 * gap + 2.0;
        let (a, b, x) = match (jump, x < 0.5) {
            (false, _) => (a, b, x),
            (_, true) => (a, a, 0.0),
            (_, false) => (b, b, 0.0),
        };
        let near = if x < 0.5 { a } else { b };
        let (from, to) = (a.vel(), b.vel());
        // Kurve durch beide Orte mit beiden Geschwindigkeiten: Ein Band mit 30 Bildern ruckelt so auch in Zeitlupe nicht
        let (x2, x3) = (x * x, x * x * x);
        let pos = a.pos * (2.0 * x3 - 3.0 * x2 + 1.0)
            + from * (gap * (x3 - 2.0 * x2 + x))
            + b.pos * (3.0 * x2 - 2.0 * x3)
            + to * (gap * (x3 - x2));
        let (p, mut q) = (a.rot(), b.rot());
        if p.dot(q) < 0.0 {
            q = -q;
        }
        self.out.begin();
        let s = &mut self.s;
        (s.pos, s.rot, s.vel) = (pos.as_dvec3(), p.slerp(q, x), from.lerp(to, x));
        s.spin = (q * p.inverse()).to_scaled_axis() / gap;
        s.steer = mix(a.steer as f32, b.steer as f32, x) / STEER;
        s.engine = mix(a.rpm as f32, b.rpm as f32, x) * RPM;
        self.out.shifted = s.gear != near.gear as i32;
        (s.gear, s.next) = (near.gear as i32, near.gear as i32);
        self.out.g = s.rot.inverse() * ((to - from) / (gap * G) + Vec3::Y);
        self.pedals.throttle = mix(a.throttle as f32, b.throttle as f32, x) / 255.0;
        self.pedals.brake = mix(a.brake as f32, b.brake as f32, x) / 255.0;
        (self.out.throttle, self.out.brake) = (self.pedals.throttle, self.pedals.brake);
        self.out.load = self.pedals.throttle;
        let (steer, way) = (s.steer, s.vel.normalize_or_zero());
        for i in 0..4 {
            let (m, n, o) = (&a.wheels[i], &b.wheels[i], &near.wheels[i]);
            let w = &mut self.s.wheels[i];
            w.spin = mix(m.spin as f32, n.spin as f32, x) / SPIN;
            w.travel = mix(m.travel as f32, n.travel as f32, x) / TRAVEL;
            (w.rate, w.steer) = (0.0, if i < 2 { steer } else { 0.0 });
            w.turn = (w.turn + w.spin * dt) % std::f32::consts::TAU;
            let up = self.s.rot * Vec3::Y;
            let at = self.wheel_pose(i, false).0 - up * self.desc.axle(i).radius;
            let load = if o.touching { self.desc.mass * G * 0.25 } else { 0.0 };
            let slide = mix(m.slide as f32, n.slide as f32, x) / SLIDE;
            let out = &mut self.out.wheels[i];
            (out.touching, out.surface, out.at, out.normal, out.load) = (o.touching, o.surface, at, up, load);
            out.slip = mix(m.slip as f32, n.slip as f32, x) / SLIP;
            out.wet = mix(m.wet as f32, n.wet as f32, x) / SLIP;
            (out.slide, out.flow) = (slide, way * slide);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CarDesc;
    use std::sync::Arc;

    #[test]
    fn a_shot_shows_the_same_car_again() {
        let (d, t) = CarDesc::preset("gt").unwrap();
        let mut c = Car::new(Arc::new(d), &t, Vec3::ZERO, Quat::IDENTITY);
        let mut film = c.clone();
        // Ein Bogen mit 40 m/s auf 80 m Radius, geschrieben mit 30 Bildern
        let (speed, round, gap) = (40.0f32, 80.0f32, 1.0 / 30.0);
        let at = |t: f32| {
            let a = speed / round * t;
            (Vec3::new(round * (a.cos() - 1.0), 0.0, -round * a.sin()), Quat::from_rotation_y(a))
        };
        let mut shot = |t: f32| {
            let (pos, rot) = at(t);
            c.place(pos, rot, speed);
            (c.s.steer, c.s.wheels[1].travel, c.out.wheels[2].slip) = (-0.05, 0.03, 1.4);
            (Shot::of(&c), c.s.pos.as_vec3())
        };
        let (a, _) = shot(1.0);
        let (_, mid) = shot(1.0 + gap * 0.5);
        let (b, _) = shot(1.0 + gap);
        film.act(&a, &b, 0.5, gap, 1.0 / 60.0);
        assert!(film.s.pos.as_vec3().distance(mid) < 0.004, "{} {mid}", film.s.pos);
        assert!((film.speed() - speed).abs() < 0.1 && (film.s.steer + 0.05).abs() < 1e-3);
        assert!((film.s.wheels[1].travel - 0.03).abs() < 0.003 && (film.out.wheels[2].slip - 1.4).abs() < 0.02);
        // Nach links: Die Kraft zeigt nach links, und oben bleibt ein g
        assert!((film.out.g.x + speed * speed / round / G).abs() < 0.1 && (film.out.g.y - 1.0).abs() < 0.05);
        let (far, _) = shot(9.0);
        film.act(&a, &far, 0.2, gap, 0.0);
        assert!(film.s.pos.as_vec3().distance(at(1.0).0) < 2.0, "a jump is not a way");
    }
}

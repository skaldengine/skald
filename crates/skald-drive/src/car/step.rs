//! Ein Schritt des Autos, geteilt in kleine von höchstens 1/480 Sekunde.
use super::{Air, Car, body::Push, wheel::Roll};
use crate::{
    G, RATE,
    surface::{Ground, Surfaces},
    tyre::Work,
};
use glam::Vec3;

impl Car {
    /// `dt` Sekunden weiter
    pub fn step(&mut self, dt: f32, ground: &dyn Ground, all: &Surfaces, air: &Air) {
        if dt <= 0.0 {
            return;
        }
        let n = (dt * RATE - 0.01).ceil().max(1.0) as u32;
        let h = dt / n as f32;
        self.out.begin();
        self.mend();
        let before = self.s.vel;
        for _ in 0..n {
            self.sub(h, ground, all, air);
            if self.mend() {
                break;
            }
        }
        let (foot, brake) = self.feet();
        let gain = (self.s.vel - before) / dt / G + Vec3::Y;
        self.out.g = self.s.rot.inverse() * gain;
        self.out.load /= n as f32;
        (self.out.throttle, self.out.brake) = (foot, brake);
        self.out.wheels.iter_mut().for_each(|w| {
            w.load /= n as f32;
            w.most /= n as f32;
            w.force /= n as f32;
            w.slide /= n as f32;
            w.flow /= n as f32;
        });
        self.out.align /= n as f32;
    }
    pub fn wait(&mut self, dt: f32) {
        for i in 0..4 {
            let o = &self.out.wheels[i];
            let work = Work { power: 0.0, speed: 0.0, load: o.load, wet: o.wet, rate: self.thirst };
            let a = i / 2;
            self.s.wheels[i].heat.step(&self.tyres[a].desc, work, self.fixed.tyre_size[a], dt);
        }
        self.s.since += dt;
        self.burn(0.0, dt);
    }
    fn sub(&mut self, h: f32, ground: &dyn Ground, all: &Surfaces, air: &Air) {
        let b = self.basis();
        let extra = self.steady();
        self.gearbox(h);
        if self.desc.lean.is_some() {
            self.lean_in(all, h);
        } else if self.desc.belts.is_some() {
            self.levers(h);
        } else {
            self.steering(all.get(self.out.wheels[0].surface), h);
        }
        let mut rolls = [0, 1, 2, 3].map(|i| self.touch(i, &b, ground, all, h));
        let old = self.s.wheels.map(|w| w.spin);
        self.driveline(&mut rolls, extra, h);

        let mut p = Push::default();
        let mid = self.s.pos.as_vec3();
        let mut hubs = [0.0; 4];
        for i in 0..4 {
            let r = &rolls[i];
            let mut push = Vec3::ZERO;
            if let Some(c) = r.touch {
                push = r.fwd * r.f.x + r.side * r.f.y + c.normal * r.load;
                // Quer zur Feder geht die Kraft durch die Lenker in den Wagen
                p.at(push - b.y_axis * push.dot(b.y_axis), c.at - mid);
            }
            let (force, new) = self.bounce(i, r, push, &b, h);
            p.at(b.y_axis * force, r.hub - mid);
            hubs[i] = new;
            // Wer ein Rad beschleunigt, stützt sich am Wagen ab
            p.t += r.axis * (self.fixed.wheel_inertia[i / 2] * (self.s.wheels[i].spin - old[i]) / h);
            self.report(i, r, push, h);
        }
        self.balance(&mut p, &b, &rolls);
        self.wind(&mut p, &b, air);
        self.ground(&mut p, &b, &rolls, ground, all, h);
        self.integrate(&p, &b, h);

        for i in 0..4 {
            let (r, a) = (&rolls[i], self.desc.axle(i));
            let point = (self.s.vel + self.s.spin.cross(r.hub - mid)).dot(b.y_axis);
            let ends = [-a.travel[1] * 1.6, a.travel[0] * 1.7];
            let w = &mut self.s.wheels[i];
            w.rate = hubs[i] - point;
            w.travel += w.rate * h;
            if w.travel < ends[0] || w.travel > ends[1] {
                w.travel = w.travel.clamp(ends[0], ends[1]);
                w.rate = 0.0;
            }
            w.turn = (w.turn + w.spin * h) % std::f32::consts::TAU;
        }
        let up = rolls.iter().all(|r| r.touch.is_none());
        self.s.air = if up { self.s.air + h } else { 0.0 };
    }
    fn report(&mut self, i: usize, r: &Roll, push: Vec3, h: f32) {
        let a = i / 2;
        let slide = glam::Vec2::new(self.s.wheels[i].spin * r.radius - r.flow.x, -r.flow.y);
        // Verschleißen und heizen kann nur, was wirklich gleitet: der Teil über der Haftung und etwas davor
        let power = (r.f * slide).abs().element_sum();
        let wet = r.touch.map_or(0.0, |c| c.spot.wet);
        let d = &self.tyres[a].desc;
        let rate = self.thirst;
        let work = Work { power, speed: r.flow.x.abs(), load: r.load, wet, rate };
        self.s.wheels[i].heat.step(d, work, self.fixed.tyre_size[a], h);
        self.leak(i, h);
        let kick = self.s.wheels[i].rate.abs();
        self.grip[i] = r.most;
        let o = &mut self.out.wheels[i];
        o.kick = o.kick.max(kick);
        let Some(c) = r.touch else { return };
        (o.touching, o.at, o.normal) = (true, c.at, c.normal);
        (o.surface, o.wet, o.who) = (c.spot.surface, c.spot.wet, c.spot.who);
        o.load += r.load;
        o.most += r.most;
        o.force += push;
        o.slip = o.slip.max(r.rho);
        o.float = self.tyres[a].float(wet, r.flow.x.abs());
        o.angle = r.slip.y.atan().to_degrees();
        o.slide += slide.length();
        o.flow += r.fwd * -slide.x + r.side * -slide.y;
        if i < 2 {
            self.out.align += r.align;
        }
    }
}

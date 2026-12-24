//! Ein Rad: Feder, Dämpfer, Anschläge, Stabilisator und die Kraft des Reifens.
use super::Car;
use crate::{
    G, belt,
    probe::{Contact, Rim, contact},
    surface::{Ground, Surfaces},
    tyre::Patch,
};
use glam::{Mat3, Vec2, Vec3};

/// Ein Rad mitten im Schritt
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Roll {
    pub touch: Option<Contact>,
    pub hub: Vec3,
    pub axis: Vec3,
    pub fwd: Vec3,
    pub side: Vec3,
    /// Tempo der Nabe und der Aufstandsfläche gegen den Boden, längs und quer
    pub flow: Vec2,
    pub slip: Vec2,
    pub load: f32,
    /// Längs und quer, N
    pub f: Vec2,
    pub most: f32,
    pub rho: f32,
    pub align: f32,
    /// N je rad/s mehr am Rad, und wie viel davon in die Verformung geht
    pub grab: f32,
    pub store: f32,
    pub drag: f32,
    pub radius: f32,
}

impl Car {
    /// Kraft der Feder samt Anschlägen auf den Wagen und ihre Steigung
    fn coil(&self, i: usize) -> (f32, f32) {
        // Beim Lenken drückt der Nachlauf das innere Vorderrad nach unten und hebt das äußere
        let lift = |i: usize| {
            let turn = &self.desc.steering;
            let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
            if i < 2 { side * turn.scrub * turn.caster.to_radians().sin() * self.s.steer.sin() } else { 0.0 }
        };
        let (a, x) = (self.desc.axle(i), self.s.wheels[i].travel + lift(i));
        let k = a.spring * 1000.0;
        let mut f = (self.fixed.rest[i / 2] + k * x).max(0.0);
        let mut slope = if f > 0.0 { k } else { 0.0 };
        let deep = x - a.travel[0] * 0.72;
        if deep > 0.0 {
            // Gummi: wird immer härter
            f += k * (2.0 * deep + 60.0 * deep * deep / a.travel[0].max(0.02));
            slope += k * (2.0 + 120.0 * deep / a.travel[0].max(0.02));
        }
        let out = -a.travel[1] - x;
        if out > 0.0 {
            f -= k * 8.0 * out;
            slope += k * 8.0;
        }
        let other = self.s.wheels[i ^ 1].travel + lift(i ^ 1);
        let bar = a.bar * 500.0;
        (f + bar * (x - other), slope + bar)
    }
    /// Dämpfer: ab einem Knick bei schnellen Stößen weicher
    fn damper(&self, i: usize, rate: f32) -> (f32, f32) {
        const KNEE: f32 = 0.13;
        const FAST: f32 = 0.42;
        let c = self.fixed.damp[i / 2][(rate < 0.0) as usize];
        let v = rate.abs();
        let f = c * (v.min(KNEE) + FAST * (v - KNEE).max(0.0)) * rate.signum();
        (f, if v < KNEE { c } else { c * FAST })
    }
    /// Reifen auf dem Boden: Last, Schlupf und Kraft bei der jetzigen Drehzahl
    pub(super) fn touch(&mut self, i: usize, b: &Mat3, g: &dyn Ground, all: &Surfaces, h: f32) -> Roll {
        let w = self.s.wheels[i];
        let a = i / 2;
        let arm = *b * (self.fixed.hub[i] + Vec3::Y * w.travel);
        let hub = self.s.pos.as_vec3() + arm;
        let turned = glam::Quat::from_mat3(b) * self.aim(i);
        let (axis, fwd, up) = (turned * Vec3::X, turned * Vec3::NEG_Z, b.y_axis);
        let (width, free) = (self.desc.axle(i).width, self.free(i));
        let mut r = Roll { hub, axis, fwd, side: axis, radius: free, ..Default::default() };
        let rim = Rim { hub, up, fwd, axis, radius: free, width };
        let under = match &self.desc.belts {
            Some(d) => belt::contact(g, &rim, &d.shape(i < 2, self.desc.wheelbase)),
            None => contact(g, all, &rim),
        };
        let Some(mut c) = under else {
            self.s.wheels[i].bend *= (-h * 30.0f32).exp();
            return r;
        };
        // Geradeaus rollt das Hinterrad durch die Spur, die das Vorderrad schon vom Wasser befreit hat
        if i >= 2 && c.spot.wet > 1.0 && self.out.wheels[i - 2].touching && self.s.steer.abs() < 0.12 {
            c.spot.wet = 1.0 + (c.spot.wet - 1.0) * 0.55;
        }
        let n = c.normal;
        r.fwd = n.cross(axis).normalize_or(fwd);
        r.side = r.fwd.cross(n);
        let vel = self.s.vel + self.s.spin.cross(c.at - self.s.pos.as_vec3()) + up * w.rate - c.spot.vel;
        let tyre = &self.tyres[a];
        let k = tyre.desc.spring * 1000.0;
        // Gummi dämpft wenig
        let damp = 0.10 * (k * self.desc.axle(i).wheel_mass).sqrt();
        r.load = (k * c.depth - damp * vel.dot(n)).clamp(0.0, k * free * 0.5);
        r.radius = (free - c.depth.min(free * 0.4) * 0.45).max(0.02);
        r.flow = Vec2::new(vel.dot(r.fwd), vel.dot(r.side));
        let roll = w.spin * r.radius;
        let slide = Vec2::new(roll - r.flow.x, -r.flow.y);
        let v = (r.flow.x.abs().max(roll.abs()).powi(2) + r.flow.y * r.flow.y).sqrt();
        // Verformung: folgt dem Schlupf über den Rollweg, im Stand ist sie eine Feder
        let mut bend = w.bend;
        for (u, s, l) in [(&mut bend.x, slide.x, tyre.relax.x), (&mut bend.y, slide.y, tyre.relax.y)] {
            let e = (v / l * h).max(1e-6);
            let keep = (-e).exp();
            *u = (*u * keep + s * h * (1.0 - keep) / e).clamp(-l, l);
        }
        let surface = all.get(c.spot.surface);
        let heat = w.heat.grip(&tyre.desc) * self.pressed(i) * (1.0 + 0.08 * self.help.stability) * c.spot.grip;
        let camber = -(axis.dot(n)).clamp(-1.0, 1.0).asin();
        let patch = Patch { load: r.load, surface, wet: c.spot.wet, camber, speed: v, extra: heat };
        r.slip = bend / tyre.relax;
        let f = tyre.force(r.slip, &patch);
        // Fast im Stand schwingt sonst das Auto auf seinen Reifen
        let slow = (-v * 0.8).exp();
        let soft = 0.9 * (f.stiff / tyre.relax.x * self.desc.mass * 0.25).sqrt() * slow;
        r.f = f.f + slide * soft;
        if r.f.length() > f.most {
            r.f *= f.most / r.f.length();
        }
        let e = (v / tyre.relax.x * h).max(1e-6);
        r.store = h * (1.0 - (-e).exp()) / e * r.radius;
        r.grab = f.stiff / tyre.relax.x * r.store + soft * r.radius;
        (r.most, r.rho, r.align, r.touch) = (f.most, f.rho, f.align, Some(c));
        let deep = (c.spot.wet - 1.0).clamp(0.0, 3.0) * 0.0009 * v;
        // Eine Kette verteilt ihr Gewicht und sinkt kaum ein
        let sinks = if self.desc.belts.is_some() { 0.35 } else { 1.0 };
        r.drag = tyre.desc.roll * (1.0 + (v / 70.0).powi(2)) + surface.drag * sinks + deep + 0.045 * w.flat;
        self.s.wheels[i].bend = bend;
        r
    }
    /// Das Rad bewegt sich gegen den Wagen. Zurück kommt, was Feder und Lenker auf den Wagen drücken, und die neue
    /// Geschwindigkeit der Nabe nach oben
    pub(super) fn bounce(&self, i: usize, r: &Roll, push: Vec3, b: &Mat3, h: f32) -> (f32, f32) {
        let (d, w) = (&self.desc, &self.s.wheels[i]);
        let (a, up) = (d.axle(i), b.y_axis);
        let (coil, k) = self.coil(i);
        let (damp, c) = self.damper(i, w.rate);
        // Lenker leiten einen Teil von Längs- und Querkraft unmittelbar weiter: Nick- und Wankzentrum
        let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
        let end = if i < 2 { -1.0 } else { 1.0 };
        let (fx, fy) = (-push.dot(b.z_axis), push.dot(b.x_axis));
        let link = end * fx * a.anti * d.centre / d.wheelbase - side * fy * a.roll_centre * 2.0 / a.track;
        let m = a.wheel_mass;
        let point = self.s.vel + self.s.spin.cross(r.hub - self.s.pos.as_vec3());
        let abs = point.dot(up) + w.rate;
        let tyre = if r.touch.is_some() { self.tyres[i / 2].desc.spring * 1000.0 } else { 0.0 };
        let f = push.dot(up) - coil - damp - link - m * G * up.y;
        let new = abs + (h * f - h * h * (k * w.rate + tyre * abs)) / (m + h * c + h * h * (k + tyre));
        let force = coil + damp + link + h * k * w.rate + (h * k + c) * (new - abs);
        (force, new)
    }
}

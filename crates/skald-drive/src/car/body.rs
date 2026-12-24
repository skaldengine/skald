//! Der Wagenkasten: Luft, Aufsetzen auf dem Boden und die Bewegung im Raum.
use super::{Air, Car, Scrape, wheel::Roll};
use crate::surface::{Ground, Surfaces};
use glam::{Mat3, Quat, Vec3};

const RHO: f32 = 1.2;

/// Kräfte auf den Wagen, gesammelt: Schwerpunkt und Drehung, Weltachsen
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Push {
    pub f: Vec3,
    pub t: Vec3,
}
impl Push {
    pub fn at(&mut self, f: Vec3, arm: Vec3) {
        self.f += f;
        self.t += arm.cross(f);
    }
}

impl Car {
    pub(super) fn wind(&self, p: &mut Push, b: &Mat3, air: &Air) {
        let (a, d) = (&self.desc.aero, &self.desc);
        let v = self.s.vel - air.wind;
        let speed = v.length();
        if speed < 0.5 {
            return;
        }
        let q = 0.5 * RHO * speed;
        let draft = air.draft.clamp(0.0, 1.0);
        let hurt = &self.hurt;
        p.f -= v * (q * a.drag * (1.0 + hurt.drag) * (1.0 - 0.45 * draft));
        // Quer steht mehr Fläche im Wind, etwas hinter dem Schwerpunkt: das hält die Spur
        let side = v.dot(b.x_axis);
        let area = d.size[0] * d.size[2] * 0.42;
        p.at(-b.x_axis * (q * side * area), b.z_axis * (d.wheelbase * 0.06));
        let ahead = v.dot(b.z_axis).powi(2) * 0.5 * RHO * (1.0 - 0.3 * draft);
        // Flügel wirken nur, solange das Auto ungefähr richtig im Wind liegt
        let flat = (-v.dot(b.z_axis) / speed).max(0.0);
        p.at(-b.y_axis * (ahead * a.front * (1.0 - hurt.down[0]) * flat), b.z_axis * self.fixed.hub[0].z);
        p.at(-b.y_axis * (ahead * a.rear * (1.0 - hurt.down[1]) * flat), b.z_axis * self.fixed.hub[2].z);
    }
    /// Ecken und Kanten des Wagens, vom Schwerpunkt aus
    fn corners(&self) -> [Vec3; 14] {
        let d = &self.desc;
        let (l, w) = (d.size[0] * 0.5, d.size[1] * 0.5);
        let (low, high) = (d.clearance - d.centre, d.size[2] - d.centre);
        let belt = low + (high - low) * 0.55;
        let z = -d.middle().z;
        let roof = [-w * 0.72, w * 0.72];
        let (front, rear) = (z - l * 0.95, z + l * 0.95);
        let v = Vec3::new;
        if let Some(lean) = &d.lean {
            // Rasten, Lenker, Heck und Kopf. Die Rasten kommen erst nach der größten Schräglage auf
            let peg = w * 0.6;
            let foot = peg * (lean.most + 5.0).to_radians().tan() - d.centre;
            let (bar, seat) = (high * 0.45, low + (high - low) * 0.4);
            return [
                v(-peg, foot, z),
                v(peg, foot, z),
                v(-peg, foot, z + l * 0.15),
                v(peg, foot, z + l * 0.15),
                v(-w, bar, z - l * 0.2),
                v(w, bar, z - l * 0.2),
                v(-w * 0.4, seat, rear),
                v(w * 0.4, seat, rear),
                v(-w * 0.3, seat, front),
                v(w * 0.3, seat, front),
                v(0.0, low, z),
                v(-w * 0.35, high, z),
                v(w * 0.35, high, z),
                v(0.0, high, z + l * 0.1),
            ];
        }
        // Über dem Anstieg der Ketten liegt der Bug höher
        let [nose, tail] = match &d.belts {
            Some(b) => [&b.front, &b.rear].map(|e| (e.at[1] - d.centre).max(low)),
            None => [low + 0.06, low + 0.08],
        };
        [
            v(-w * 0.8, nose, front),
            v(w * 0.8, nose, front),
            v(-w * 0.8, tail, rear),
            v(w * 0.8, tail, rear),
            v(-w * 0.9, low, z),
            v(w * 0.9, low, z),
            v(-w * 0.9, belt, front),
            v(w * 0.9, belt, front),
            v(-w * 0.9, belt, rear),
            v(w * 0.9, belt, rear),
            v(roof[0], high, z - l * 0.15),
            v(roof[1], high, z - l * 0.15),
            v(roof[0], high, z + l * 0.35),
            v(roof[1], high, z + l * 0.35),
        ]
    }
    /// Setzt der Wagen auf? Nur fragen, wenn eine Ecke der Ebene unter den Rädern nahe kommt
    pub(super) fn ground(&mut self, p: &mut Push, b: &Mat3, rolls: &[Roll; 4], g: &dyn Ground, all: &Surfaces, h: f32) {
        let mid = self.s.pos.as_vec3();
        let on = rolls.iter().filter(|r| r.touch.is_some()).count();
        let even = rolls.iter().all(|r| r.touch.is_some_and(|c| c.spot.even));
        let near = |at: Vec3| {
            on < 3
                || rolls.iter().filter_map(|r| r.touch).any(|c| {
                    let far = (at - c.at).length();
                    (at - c.at).dot(c.normal) < if even { 0.012 } else { 0.03 + 0.05 * far }
                })
        };
        let (k, m) = (self.desc.mass * 900.0, self.desc.mass);
        for c in self.corners() {
            let arm = *b * c;
            if !near(mid + arm) {
                continue;
            }
            let len = arm.length();
            let Some(s) = g.cast(mid, arm / len, len) else { continue };
            let n = s.normal;
            let depth = ((s.dist - len) * n.dot(arm / len)).max(0.0);
            let v = self.s.vel + self.s.spin.cross(arm) - s.vel;
            let into = -v.dot(n);
            self.out.hit = self.out.hit.max(if depth < 0.01 { into } else { 0.0 });
            // Blech gibt nach und federt kaum zurück
            let load = (k * depth.min(0.25) + into * m * if into > 0.0 { 14.0 } else { 5.0 }).max(0.0);
            let flat = v + n * into;
            let speed = flat.length();
            let surface = all.get(s.surface);
            let mu = 0.42 + 0.25 * surface.loose;
            // Reibung höchstens so groß, dass sie in einem Schritt anhält
            let rub = (mu * load).min(speed * m * 0.12 / h);
            p.at(n * load - flat.normalize_or_zero() * rub, arm);
            if load > self.out.scrape.map_or(m * 0.4, |o| o.force) {
                self.out.scrape = Some(Scrape { at: mid + arm, normal: n, vel: v, force: load, surface: s.surface });
            }
        }
    }
    pub(super) fn integrate(&mut self, p: &Push, b: &Mat3, h: f32) {
        // Nach oben hängen nur die gefederten Teile daran, zur Seite alles
        let local = b.transpose() * p.f;
        let a = local / Vec3::new(self.desc.mass, self.fixed.sprung, self.desc.mass);
        self.s.vel += (*b * a - Vec3::Y * crate::G) * h;
        let i = self.fixed.inertia;
        let w = b.transpose() * self.s.spin;
        let turn = (b.transpose() * p.t - w.cross(i * w)) / i;
        self.s.spin = (*b * (w + turn * h)).clamp_length_max(25.0);
        self.s.pos += (self.s.vel * h).as_dvec3();
        self.s.rot = (Quat::from_scaled_axis(self.s.spin * h) * self.s.rot).normalize();
    }
}

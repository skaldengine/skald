//! Der Rechenschritt eines Bildes.
use super::{Moved, Phys, Tag, g, layer::FIRM, v};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;
use skald_work::Instant;

impl Phys {
    /// Lose Teile bewegen. Meldet die Lagen aller, die wach sind oder gerade einschliefen.
    pub fn step(&mut self, dt: f32, mut f: impl FnMut(u32, Vec3, Quat)) {
        self.heard.clear();
        self.rolled.clear();
        if self.bodies.is_empty() && self.others == 0 {
            // Suchbaum für Sehstrahlen und Figuren trotzdem aktuell halten
            self.w.detect_collisions(&(), &());
            return;
        }
        // Lange Bilder in Stücken rechnen, sonst rutschen Stapel und Ketten reißen
        let n = if dt > 0.0 { self.rules.steps * (dt * 60.0 / 1.25).ceil().clamp(1.0, 4.0) as u32 } else { 1 };
        self.w.gravity = v(self.rules.gravity);
        self.w.integration_parameters.num_solver_iterations = self.rules.iterations;
        self.w.integration_parameters.dt = if dt > 0.0 { (dt / n as f32).max(1e-4) } else { 0.0 };
        let awake = self.share_out();
        self.forget_order();
        let t = Instant::now();
        for _ in 0..n {
            self.w.step_with_events(&self.apart, &self.ear);
            self.report_lost();
        }
        self.pace.feel(awake, t.elapsed().as_secs_f32() * 1e3 / n as f32);
        self.hear();
        let old = std::mem::take(&mut self.dozing);
        let mut old = old.into_iter().peekable();
        for (id, h) in &self.bodies {
            let b = &self.w.bodies[*h];
            if b.is_sleeping() {
                // Schlief es schon im letzten Bild, liegt es noch genauso da. Beide Listen sind nach Nummern geordnet
                while old.next_if(|o| o < id).is_some() {}
                self.dozing.push(*id);
                if old.peek() == Some(id) {
                    continue;
                }
            }
            let (p, r) = (g(b.translation()), b.rotation());
            let q = Quat::from_xyzw(r.x, r.y, r.z, r.w);
            // Worauf Figuren stehen können, trägt sie im nächsten Bild mit
            let firm = |c: &ColliderHandle| self.w.colliders[*c].collision_groups().memberships.intersects(FIRM);
            if !b.is_sleeping() && b.colliders().iter().any(firm) && self.hulls.get(id).is_none_or(|h| h.boat.is_none())
            {
                let dt = self.w.integration_parameters.dt * n as f32;
                let turn = Quat::from_scaled_axis(g(b.angvel()) * dt);
                let from = (p - g(b.velocity_at_point(v(p))) * dt, turn.inverse() * q);
                let who = |c: &ColliderHandle| Tag::of(self.w.colliders[*c].user_data).id;
                let on = b.colliders().iter().filter(|c| firm(*c));
                self.rolled.extend(on.map(|c| Moved { handle: *c, id: who(c), from, to: (p, q) }));
            }
            f(*id, p, q);
        }
    }
}

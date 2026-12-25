//! Autos in der Nähe bekommen ihre Dinge und geben sie wieder her.
use super::{How, Streets, TAG, watch::far};
use crate::{scene::EntityDesc, world::World};
use glam::{EulerRot, Quat};

/// So viel weiter weg muss es sein, bis es wieder einfacher wird, m
const SLACK: f32 = 15.0;
/// So viele wechseln höchstens in einem Bild
const MANY: usize = 4;
/// So schnell gleitet es zurück auf seine Spur, 1/s
const EASE: f32 = 2.5;

impl Streets {
    pub(super) fn show(&mut self, w: &mut World, eyes: &[glam::Vec3]) {
        self.daylight(w);
        let mut left = if self.begun { MANY } else { usize::MAX };
        for i in 0..self.seen.len() {
            let a = &self.flow.agents[i];
            if a.loose {
                continue;
            }
            let (how, d) = (self.seen[i].how, far(eyes, a.spot(&self.flow.net, 0.0).0));
            let edge = |by: f32, now: bool| by + if now { SLACK } else { 0.0 };
            let want = if d < edge(self.desc.near, how == How::Near) {
                How::Near
            } else if d < edge(self.desc.far, how != How::Away) {
                How::Far
            } else {
                How::Away
            };
            if want != how && left > 0 {
                left -= 1;
                self.swap(w, i, want);
            }
            if self.seen[i].how != How::Away && !self.place(w, i) {
                // Ein Skript hat es entfernt
                self.elsewhere(i, eyes);
            }
        }
    }
    fn swap(&mut self, w: &mut World, i: usize, want: How) {
        let (pos, rot) = self.pose(w, i, want == How::Near);
        let s = &mut self.seen[i];
        if s.thing > 0 {
            w.remove(s.thing);
        }
        (s.how, s.thing, s.slide) = (want, 0, None);
        let a = &self.flow.agents[i];
        let sort = &self.sorts[a.kind as usize];
        let body = &sort.make.desc.model;
        // Jedes behält seine Farben, egal wie oft es kommt und geht
        let luck = (i as u32).wrapping_mul(2_654_435_761) as usize >> 8;
        let paint = sort.paint.iter().enumerate();
        let paint = paint.map(|(k, (part, all))| (part.clone(), all[(luck + k * 7) % all.len()].clone()));
        let turn = rot.to_euler(EulerRot::YXZ);
        let rot = [turn.0, turn.1, turn.2].map(f32::to_degrees);
        let mut d = EntityDesc { pos, rot, tags: vec![TAG.into()], paint: paint.collect(), ..Default::default() };
        match want {
            How::Away => return,
            How::Near => d.car = Some(sort.make.name.clone()),
            How::Far => {
                d.model = if sort.far.is_empty() { body.clone() } else { sort.far.clone() };
                let known = w.materials_of(&d.model);
                d.paint.retain(|part, _| known.contains(part));
                (d.far, d.glow) = (self.desc.far + SLACK * 2.0, if self.dark { 1.0 } else { 0.0 });
                if d.model.is_empty() {
                    return;
                }
            }
        }
        let vel = a.spot(&self.flow.net, 0.0).1 * a.v;
        // Alle Modelle und Farben sind beim Laden geprüft. Geht es trotzdem nicht, bleibt es unsichtbar
        s.thing = w.spawn(&d).unwrap_or(0);
        if let Some(v) = w.car_mut(s.thing) {
            (v.led, v.car.s.vel) = (true, vel);
        }
    }
    /// Das Ding dorthin stellen, wo das Auto auf seiner Spur ist. `false`: Es gibt das Ding nicht mehr
    fn place(&mut self, w: &mut World, i: usize) -> bool {
        let near = self.seen[i].how == How::Near;
        if self.seen[i].thing == 0 {
            return true;
        }
        let (mut pos, mut rot) = self.pose(w, i, near);
        let s = &mut self.seen[i];
        if let Some((off, turn)) = s.slide {
            let k = (-EASE * w.dt).exp();
            let (off, turn) = (off * k, Quat::IDENTITY.slerp(turn, k));
            (pos, rot) = (pos + off, (rot * turn).normalize());
            s.slide = (off.length_squared() > 1e-5 || turn.w.abs() < 0.99999).then_some((off, turn));
        }
        let Some(e) = w.get_mut(s.thing) else { return false };
        (e.pos, e.rot) = (pos, rot);
        if !near {
            e.glow = if self.dark { 1.0 } else { 0.0 };
        } else if let Some(v) = w.car_mut(s.thing) {
            v.cabin.lights = if self.dark { 1.0 } else { 0.0 };
        }
        true
    }
    /// Einmal in der Sekunde nachsehen, ob es dunkel ist
    fn daylight(&mut self, w: &World) {
        if self.begun && self.flow.now.fract() >= w.dt as f64 {
            return;
        }
        let env = &w.scene.env;
        let high = w.sun().map_or(env.sun_height, |s| s.y.clamp(-1.0, 1.0).asin().to_degrees());
        self.dark = env.moon || high < if self.dark { 5.0 } else { 2.0 };
    }
}

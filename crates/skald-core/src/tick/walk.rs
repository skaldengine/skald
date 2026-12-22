//! Figuren bewegen: Animation weiterdrehen, laufen, ausweichen, fallen, danach die Haltung berechnen.
use crate::{
    anim::Input as AnimInput,
    world::{Char, Entity, Event, Look, World},
};
use glam::{Quat, Vec3};

/// Was eine Figur über die anderen wissen muss
struct Other {
    id: u32,
    pos: Vec3,
    radius: f32,
    weight: f32,
    solid: bool,
}
impl Other {
    /// Kann diese Figur `e` im Weg stehen?
    fn blocks(&self, e: &Entity, c: &Char) -> bool {
        self.id != e.id && self.solid && c.solid && (self.pos.y - e.pos.y).abs() <= 3.0
    }
}

impl World {
    pub(super) fn move_chars(&mut self, chars: &[usize], wind: Vec3) {
        let others: Vec<Other> = chars
            .iter()
            .map(|i| {
                let e = &self.entities[*i];
                let c = e.char.as_ref().unwrap();
                Other {
                    id: e.id,
                    pos: e.pos,
                    radius: c.desc.radius * e.scale.x,
                    weight: c.desc.weight,
                    solid: c.solid && e.visible,
                }
            })
            .collect();
        for &i in chars {
            let look = self.look_at(i);
            let e = &mut self.entities[i];
            let c = e.char.as_mut().unwrap();
            if c.frozen {
                c.vel = Vec3::ZERO;
            }
            if c.anim.rig.free.is_some() {
                glide(e, self.dt, wind);
            } else {
                self.move_char(i, &others, look, wind);
            }
        }
    }
    /// Wohin die Figur blicken soll
    fn look_at(&self, i: usize) -> Option<Vec3> {
        match self.entities[i].char.as_ref().unwrap().look {
            Look::None => None,
            Look::At(p) => Some(p),
            Look::Entity(id) => self
                .get(id)
                .map(|t| t.char.as_ref().and_then(|c| c.anim.bone_pos("head")).unwrap_or(t.pos + Vec3::Y * 0.2)),
        }
    }
    fn move_char(&mut self, i: usize, others: &[Other], look: Option<Vec3>, wind: Vec3) {
        let dt = self.dt;
        let e = &mut self.entities[i];
        let (id, s) = (e.id, e.scale.x);
        let c = e.char.as_mut().unwrap();
        // Eingefrorene Figuren brauchen trotzdem eine erste Haltung
        let adt = if c.frozen && !c.anim.is_fresh() { 0.0 } else { dt };
        let root = c.anim.advance(adt) * c.anim.rig.unit() * s * c.root_scale;
        for ev in c.anim.fired.drain(..) {
            self.events.push(Event::Anim { entity: id, name: ev.name, value: ev.value });
        }
        if let Some(clip) = c.anim.finished.take() {
            self.events.push(Event::Done { entity: id, clip });
        }
        let d = c.want - c.vel;
        c.vel += d.clamp_length_max(c.desc.accel * dt);
        let mv = way(e, others, root, dt);
        let real = self.walk(i, mv);
        if adt > 0.0 {
            self.pose(i, adt, real, look, wind);
        }
        self.wade(i, real);
        self.footfalls(i, real);
    }
    /// Um `mv` bewegen, an Wänden entlang und auf dem Boden. Gibt die wirkliche Geschwindigkeit zurück.
    fn walk(&mut self, i: usize, mv: Vec3) -> Vec3 {
        let dt = self.dt;
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        let (s, old) = (e.scale.x, e.pos);
        let mut p = if c.solid {
            self.phys.slide(e.id, old, c.desc.radius * s, c.desc.height * s, mv, dt.max(1e-3))
        } else {
            old + mv
        };
        c.vy -= 19.0 * dt;
        p.y = old.y + c.vy * dt;
        let gy = self.height.as_ref().map_or(0.0, |h| h.at(p.x, p.z));
        // Bergab am Boden bleiben
        c.grounded = p.y <= gy || (c.grounded && c.vy <= 0.0 && p.y < gy + 0.45);
        if c.grounded {
            p.y = gy;
            c.vy = 0.0;
        }
        e.pos = p;
        e.rot = Quat::from_rotation_y(c.yaw.to_radians());
        // Gegen eine Wand laufen: Geschwindigkeit geht verloren
        let (want, got) = (Vec3::new(mv.x, 0.0, mv.z).length(), Vec3::new(p.x - old.x, 0.0, p.z - old.z).length());
        if want > 1e-5 && got < want * 0.4 {
            c.vel *= 1.0 - 8.0 * dt;
        }
        if dt > 1e-5 { (p - old) / dt } else { Vec3::ZERO }
    }
    fn pose(&mut self, i: usize, dt: f32, real: Vec3, look: Option<Vec3>, wind: Vec3) {
        let h = self.height.as_deref();
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        // Füße sinken fast so tief ein, wie ihr Abdruck ist
        let sink = c.desc.print[2] * 0.8 * e.scale.x;
        let input = AnimInput {
            pos: e.pos,
            yaw: c.yaw,
            scale: e.scale.x,
            vel: Vec3::new(real.x, 0.0, real.z),
            look,
            wind,
            airborne: !c.grounded,
            second: c.desc.weapon.as_ref().map_or(0.115, |w| w.second),
        };
        c.anim.solve(&input, dt, &|x, z| h.map_or((0.0, Vec3::Y), |h| (h.at(x, z) - sink, h.normal(x, z))));
    }
}
/// Weg in diesem Bild: Geschwindigkeit, Ausfallschritt der Animation (`root`) und Abstand zu den anderen
fn way(e: &Entity, others: &[Other], root: Vec3, dt: f32) -> Vec3 {
    let (s, c) = (e.scale.x, e.char.as_ref().unwrap());
    let radius = c.desc.radius * s;
    let mut lunge = Quat::from_rotation_y(c.yaw.to_radians()) * root;
    // Ausfallschritte enden vor dem Gegner, sonst landet die Klinge hinter ihm
    for o in others.iter().filter(|o| o.blocks(e, c)) {
        let to = Vec3::new(o.pos.x - e.pos.x, 0.0, o.pos.z - e.pos.z);
        let (d, room) = (to.length(), to.length() - radius - o.radius - c.desc.gap * s);
        if d < 1e-3 {
            continue;
        }
        let into = lunge.dot(to / d);
        if into > 0.6 * lunge.length() && into > room {
            lunge -= to / d * (into - room.max(0.0));
        }
    }
    let mut mv = c.vel * dt + lunge;
    for o in others.iter().filter(|o| o.blocks(e, c)) {
        let d = Vec3::new(e.pos.x - o.pos.x, 0.0, e.pos.z - o.pos.z);
        let gap = radius + o.radius - d.length();
        if gap > 0.0 {
            mv += d.normalize_or(Vec3::X) * gap * (o.weight / (o.weight + c.desc.weight)) * 0.6;
        }
    }
    mv.y = 0.0;
    mv
}
/// Freier Körper: folgt seiner Linie, statt zu laufen
fn glide(e: &mut Entity, dt: f32, wind: Vec3) {
    let c = e.char.as_mut().unwrap();
    let first = c.anim.is_fresh();
    c.anim.advance(dt);
    if let Some(p) = c.anim.line.at.first() {
        let v = (*p - e.pos) / dt.max(1e-4);
        c.vel = if first { Vec3::ZERO } else { v };
        e.pos = *p;
    }
    if !c.frozen || first {
        let input = AnimInput {
            pos: e.pos,
            yaw: c.yaw,
            scale: e.scale.x,
            vel: c.vel,
            look: None,
            wind,
            airborne: true,
            second: 0.0,
        };
        c.anim.solve_free(&input, dt);
    }
}

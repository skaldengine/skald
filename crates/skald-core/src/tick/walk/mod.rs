//! Figuren bewegen: Animation weiterdrehen, laufen, ausweichen, fallen, danach die Haltung berechnen.
mod pose;
mod ride;
mod step;

use crate::{
    anim::Input as AnimInput,
    world::{Char, Entity, Event, Look, World},
};
use glam::{Quat, Vec3};
use step::Mover;

/// Was eine Figur über die anderen wissen muss
struct Other {
    id: u32,
    pos: Vec3,
    radius: f32,
    height: f32,
    weight: f32,
    solid: bool,
}
impl Other {
    /// Kann diese Figur `e` im Weg stehen? Nicht, wenn eine über den Kopf der anderen geht, etwa auf einer Brücke.
    fn blocks(&self, e: &Entity, c: &Char) -> bool {
        let up = self.pos.y - e.pos.y;
        let room = if up > 0.0 { c.desc.height * e.scale.y } else { self.height };
        self.id != e.id && self.solid && c.solid && up.abs() <= room.min(3.0)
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
                    height: c.desc.height * e.scale.y,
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
            if e.rope.is_some() {
                continue;
            }
            if c.anim.rig.free.is_some() {
                glide(e, self.dt, wind);
            } else {
                self.move_char(i, &others, look, wind);
            }
        }
    }
    /// Seile schwingen, nachdem sich jede Figur bewegt hat, die an einem hängt
    pub(super) fn ropes(&mut self, chars: &[usize], wind: Vec3) {
        if !chars.iter().any(|i| self.entities[*i].rope.is_some()) {
            return;
        }
        self.move_ropes(wind);
        for &i in chars {
            let e = &mut self.entities[i];
            let (Some(r), Some(c)) = (&e.rope, &mut e.char) else { continue };
            if !r.asleep() || c.anim.is_fresh() {
                (c.anim.line.at, c.anim.line.up) = (r.p.clone(), r.sides());
                glide(e, self.dt, wind);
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
        if adt > 0.0 && self.traverse(i, look, wind) {
            self.wade(i, self.entities[i].char.as_ref().unwrap().vel);
            return;
        }
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        let d = c.want - c.vel;
        c.vel += d.clamp_length_max(c.desc.accel * dt);
        let mv = way(e, others, root, dt);
        let (near, real) = self.walk(i, mv);
        if adt > 0.0 {
            self.pose(i, near, real, look, wind);
        }
        self.wade(i, real);
        self.footfalls(i, real);
    }
    /// Um `mv` bewegen, an Wänden entlang und auf dem Boden. Gibt zurück, ob feste Körper in der Nähe sind, und die
    /// wirkliche Geschwindigkeit.
    fn walk(&mut self, i: usize, mv: Vec3) -> (bool, Vec3) {
        let (dt, eye) = (self.dt, self.cam.pos);
        let Self { entities, phys, height, .. } = self;
        let e = &mut entities[i];
        let (id, s, old) = (e.id, e.scale.x, e.pos);
        let c = e.char.as_mut().unwrap();
        c.stance.settle(old, s);
        let mv = mv + c.stance.push * dt;
        // So weit reichen in diesem Bild der Leib und die Füße, auch der nächste Schritt
        let wide = c.desc.radius * s + mv.length() + (c.vel.length() * 0.4).max(0.6 * s);
        let (low, high) =
            (c.step(s) * 1.4 + wide * 0.8 - (c.vy * dt).min(0.0), c.desc.height * s + (c.vy * dt).max(0.0));
        let mut foot = phys.footing(height.as_deref(), id);
        if c.solid {
            foot = foot.within(old - Vec3::new(wide, low, wide), old + Vec3::new(wide, high, wide));
        }
        let m = Mover::new(phys, foot, c.build(id, s), c, s);
        let was = c.grounded;
        let mut p = old;
        // Unter dem Gelände ist nichts, dorthin kommt nur, wen ein Skript versetzt
        let soil = foot.terrain(p.x, p.z).y;
        if soil > p.y + m.step {
            p.y = soil;
        }
        if foot.near && c.solid {
            p += phys.free(&m.build, p);
        }
        let from = p;
        p = m.go(&mut c.stance, c.grounded, p, mv);
        p = m.fall(c, p, dt);
        let d = p - from;
        // Stufen federt der Körper ab. Reines Gelände hat keine, und aus der Ferne sieht es niemand.
        let (jump, aim) = if was && c.grounded && foot.near && eye.distance(p) < pose::FINE * s {
            (d.y, m.ahead(p, d / dt.max(1e-3)) - p.y)
        } else {
            (0.0, 0.0)
        };
        c.stance.soften(jump, aim, m.step * 1.3, dt);
        // Gegen eine Wand laufen: Geschwindigkeit geht verloren
        let (want, got) = (Vec3::new(mv.x, 0.0, mv.z).length(), Vec3::new(d.x, 0.0, d.z).length());
        if want > 1e-5 && got < want * 0.4 {
            c.vel *= 1.0 - 8.0 * dt;
        }
        // Zwischen Felsen eingeklemmt: nach einer halben Sekunde herausklettern lassen
        let stuck = foot.near && c.grounded && c.want.length() > 0.3 && got < 0.1 * c.want.length() * dt;
        c.stance.stuck = if stuck { c.stance.stuck + dt } else { 0.0 };
        c.stance.climb -= dt;
        if c.stance.stuck > 0.5 {
            c.stance.stuck = 0.0;
            c.stance.climb = if m.enclosed(&c.stance, p) { 1.2 } else { 0.0 };
        }
        c.stance.last = p;
        (e.pos, e.rot) = (p, Quat::from_rotation_y(c.yaw.to_radians()));
        (foot.near, if dt > 1e-5 { (p - old) / dt } else { Vec3::ZERO })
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
        // Ein Seil bleibt, wo es fest ist, auch wenn sein Anfang gerade fliegt
        if e.rope.is_none() {
            e.pos = *p;
        }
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
            ..Default::default()
        };
        c.anim.solve_free(&input, dt);
    }
}

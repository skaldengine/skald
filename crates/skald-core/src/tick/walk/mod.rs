//! Figuren bewegen: Animation weiterdrehen, laufen, ausweichen, fallen, danach die Haltung berechnen.
mod drive;
mod face;
mod long;
mod pose;
mod reach;
mod ride;
mod saddle;
mod step;

use crate::{
    anim::Input as AnimInput,
    world::{Char, Entity, Event, Fate, Look, World},
};
pub use drive::Led;
use glam::{Quat, Vec3};
use skald_work::part;
use step::Mover;

/// Was eine Figur über die anderen wissen muss
struct Other {
    id: u32,
    pos: Vec3,
    radius: f32,
    height: f32,
    weight: f32,
    solid: bool,
    /// Halber Leib, siehe [`long`]
    half: Option<Vec3>,
}
impl Other {
    fn of(e: &Entity, c: &Char) -> Self {
        Other {
            id: e.id,
            pos: e.pos,
            radius: c.desc.radius * e.scale.x,
            height: c.desc.height * e.scale.y,
            weight: c.desc.weight,
            solid: e.stands() && c.mount.is_none(),
            half: long::reach(e, c),
        }
    }
    /// Kann diese Figur `e` im Weg stehen? Nicht, wenn eine über den Kopf der anderen geht, etwa auf einer Brücke.
    fn blocks(&self, e: &Entity, c: &Char) -> bool {
        let up = self.pos.y - e.pos.y;
        let room = if up > 0.0 { c.desc.height * e.scale.y } else { self.height };
        self.id != e.id && self.solid && c.solid && up.abs() <= room.min(3.0)
    }
}

impl World {
    pub(super) fn move_chars(&mut self, chars: &[usize], wind: Vec3) {
        let others: Vec<Other> =
            chars.iter().map(|i| &self.entities[*i]).map(|e| Other::of(e, e.char.as_ref().unwrap())).collect();
        for &i in chars {
            let look = self.look_at(i);
            let e = &mut self.entities[i];
            let c = e.char.as_mut().unwrap();
            if c.mount.is_some() {
                continue;
            }
            if c.frozen {
                c.vel = Vec3::ZERO;
            }
            if c.is_down() {
                continue;
            }
            if c.doll.as_ref().is_some_and(|d| d.fate == Fate::Rising) {
                c.want = Vec3::ZERO;
            }
            if e.rope.is_some() {
                continue;
            }
            if c.anim.rig.free.is_some() {
                part!("long bodies");
                glide(e, self.dt, wind);
            } else {
                self.move_char(i, &others, look, wind);
            }
        }
        self.seat_riders(chars, wind);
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
            Look::Entity(id) => {
                self.get(id).map(|t| t.char.as_ref().and_then(|c| c.anim.head_pos()).unwrap_or(t.pos + Vec3::Y * 0.2))
            }
        }
    }
    fn move_char(&mut self, i: usize, others: &[Other], look: Option<Vec3>, wind: Vec3) {
        let dt = self.dt;
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        if let Some(l) = c.led.take() {
            return self.follow_lead(i, l, look, wind);
        }
        // Eingefrorene Figuren brauchen trotzdem eine erste Haltung
        let adt = if c.frozen && !c.anim.is_fresh() { 0.0 } else { dt };
        let root = {
            part!("clips");
            self.clip_time(i, adt)
        };
        if adt > 0.0 && self.traverse(i, look, wind) {
            self.wade(i, self.entities[i].char.as_ref().unwrap().vel);
            return;
        }
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        let d = c.want - c.vel;
        c.vel += d.clamp_length_max(c.desc.accel * dt);
        let mv = way(e, others, root, dt);
        let (near, real) = {
            part!("walking");
            self.walk(i, mv)
        };
        if adt > 0.0 {
            {
                part!("poses");
                self.pose(i, near, real, look, wind);
            }
            part!("faces");
            self.animate_face(i, look);
        }
        self.wade(i, real);
        self.footfalls(i, real);
    }
    /// Animationen weiterdrehen und ihre Ereignisse melden. Gibt ihren Weg zurück, Meter in Figurachsen
    fn clip_time(&mut self, i: usize, dt: f32) -> Vec3 {
        let e = &mut self.entities[i];
        let (id, s, c) = (e.id, e.scale.x, e.char.as_mut().unwrap());
        let root = c.anim.advance(dt) * c.anim.rig.unit() * s * c.root_scale;
        let root = c.anim.guide(root, e.pos, &mut c.yaw, c.anim.rig.unit() * s * c.root_scale, dt);
        for ev in c.anim.fired.drain(..) {
            self.events.push(Event::Anim { entity: id, name: ev.name, value: ev.value });
        }
        if let Some(clip) = c.anim.finished.take() {
            self.events.push(Event::Done { entity: id, clip });
        }
        root
    }
    /// Um `mv` bewegen, an Wänden entlang und auf dem Boden. Gibt zurück, ob feste Körper in der Nähe sind, und die
    /// wirkliche Geschwindigkeit.
    fn walk(&mut self, i: usize, mv: Vec3) -> (bool, Vec3) {
        let (dt, eye) = (self.dt, self.eye(self.entities[i].pos));
        let Self { entities, phys, height, .. } = self;
        let e = &mut entities[i];
        let (id, s, old) = (e.id, e.scale.x, e.pos);
        let half = long::reach(e, e.char.as_ref().unwrap());
        let c = e.char.as_mut().unwrap();
        c.stance.settle(old, s);
        let mv = mv + c.stance.push * dt;
        // So weit reichen in diesem Bild der Leib und die Füße, auch der nächste Schritt
        let wide =
            c.desc.radius * s + half.map_or(0.0, Vec3::length) + mv.length() + (c.vel.length() * 0.4).max(0.6 * s);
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
        if soil > p.y + m.step && !foot.inside(p) {
            p.y = soil;
        }
        if foot.near && c.solid {
            p += phys.free(&m.build, p);
        }
        let from = p;
        p = m.go(&mut c.stance, c.grounded, p, mv);
        p = m.fall(c, p, dt);
        if let Some(half) = half.filter(|_| foot.near && c.solid && c.grounded) {
            p += long::ends(phys, &foot, &m.build, p, half, dt);
        }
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
    let (radius, half) = (c.desc.radius * s, long::reach(e, c));
    let mut lunge = Quat::from_rotation_y(c.yaw.to_radians()) * root;
    // Ausfallschritte enden vor dem Gegner, sonst landet die Klinge hinter ihm
    for o in others.iter().filter(|o| o.blocks(e, c)) {
        let to = long::between(e.pos, half, o.pos, o.half);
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
        let d = -long::between(e.pos, half, o.pos, o.half);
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

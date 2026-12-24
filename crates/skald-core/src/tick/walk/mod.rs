//! Figuren bewegen: Animation weiterdrehen, laufen, ausweichen, fallen, danach die Haltung berechnen.
mod crowd;
mod drive;
mod face;
mod far;
mod lift;
mod long;
mod pose;
mod reach;
mod ride;
mod saddle;
mod step;

use crate::{
    anim::Input as AnimInput,
    world::{Entity, Event, Fate, Look, World},
};
use crowd::Others;
pub use drive::Led;
use glam::{Quat, Vec3};
use lift::Pool;
use pose::Job;
use skald_work::part;
use step::Mover;

impl World {
    pub(super) fn move_chars(&mut self, chars: &[usize], wind: Vec3) {
        let others = Others::new(&self.entities, chars);
        let clock = self.figures.clock;
        let start = clock.now();
        self.lead_pairs();
        let mut jobs = vec![];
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
                self.told(i);
                self.ended(i);
            } else {
                jobs.extend(self.move_char(i, &others, look, wind));
            }
        }
        self.keep_pairs();
        self.follow_ties(jobs.iter().map(|j| j.i));
        let walked = clock.now();
        let posed = {
            part!("poses");
            self.pose_all(&jobs, wind)
        };
        let f = &mut self.figures;
        (f.frames, f.posed, f.all) = (f.frames + 1, f.posed + posed, f.all + jobs.len() as u32);
        f.walk += (walked - start) as f64 * 1e-9;
        f.pose += (clock.now() - walked) as f64 * 1e-9;
        part!("faces");
        for j in jobs {
            self.animate_face(j.i, j.look);
            self.footfalls(j.i, j.real);
            self.told(j.i);
        }
        self.seat_riders(chars, wind, false);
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
    /// Einen Schritt gehen. Zurück kommt, was die Haltung danach wissen muss
    fn move_char(&mut self, i: usize, others: &Others, look: Option<Vec3>, wind: Vec3) -> Option<Job> {
        let dt = self.dt;
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        if let Some(l) = c.led.take() {
            return Some(self.follow_lead(i, l, look));
        }
        // Eingefrorene Figuren brauchen trotzdem eine erste Haltung
        let adt = if c.frozen && !c.anim.is_fresh() { 0.0 } else { dt };
        let root = {
            part!("clips");
            self.clip_time(i, adt)
        };
        if adt > 0.0 && self.traverse(i, look, wind) {
            self.wade(i, self.entities[i].char.as_ref().unwrap().vel);
            return None;
        }
        let e = &mut self.entities[i];
        let c = e.char.as_mut().unwrap();
        // Angehalten an der Wand oder im Wasser: Auch die Schwerkraft wartet
        if adt == 0.0 && c.travel.as_ref().is_some_and(|t| t.attached()) {
            return None;
        }
        let d = c.wish() - c.vel;
        c.reel = (c.reel - dt).max(0.0);
        c.vel += d.clamp_length_max(c.grip() * dt);
        let mv = others.way(e, root, dt);
        let (near, real) = {
            part!("walking");
            self.walk(i, mv)
        };
        self.wade(i, real);
        (adt > 0.0).then_some(Job { i, near, real, look })
    }
    /// Animationen weiterdrehen und ihre Ereignisse melden. Gibt ihren Weg zurück, Meter in Figurachsen
    fn clip_time(&mut self, i: usize, dt: f32) -> Vec3 {
        let e = &mut self.entities[i];
        let (s, c) = (e.scale.x, e.char.as_mut().unwrap());
        let root = c.anim.advance(dt) * c.anim.rig.unit() * s * c.root_scale;
        let root = c.anim.guide(root, e.pos, &mut c.yaw, c.anim.rig.unit() * s * c.root_scale, dt);
        self.told(i);
        self.ended(i);
        root
    }
    /// Melden, dass eine Animation zu Ende ist
    fn ended(&mut self, i: usize) {
        let e = &mut self.entities[i];
        if let Some(clip) = e.char.as_mut().and_then(|c| c.anim.finished.take()) {
            self.events.push(Event::Done { entity: e.id, clip });
        }
    }
    /// Marken der Animationen melden
    fn told(&mut self, i: usize) {
        let e = &mut self.entities[i];
        let (id, Some(c)) = (e.id, &mut e.char) else { return };
        for ev in c.anim.fired.drain(..) {
            self.events.push(Event::Anim { entity: id, name: ev.name, value: ev.value });
        }
    }
    /// Wasser, in dem dieses Tier schwimmen könnte
    fn pool(&self, i: usize) -> Option<Pool> {
        let e = &self.entities[i];
        let draft = e.char.as_ref()?.draft(e.scale.x)?;
        self.wet(e.pos).map(|w| Pool { line: w.y - draft, flow: w.flow })
    }
    /// Um `mv` bewegen, an Wänden entlang und auf dem Boden. Gibt zurück, ob feste Körper in der Nähe sind, und die
    /// wirkliche Geschwindigkeit.
    fn walk(&mut self, i: usize, mv: Vec3) -> (bool, Vec3) {
        let (dt, eye, pool) = (self.dt, self.eye(self.entities[i].pos), self.pool(i));
        let Self { entities, phys, height, .. } = self;
        let e = &mut entities[i];
        let (id, s, old) = (e.id, e.scale.x, e.pos);
        let half = long::reach(e, e.char.as_ref().unwrap());
        let c = e.char.as_mut().unwrap();
        c.stance.settle(old, s);
        let flow = pool.filter(|_| c.stance.float).map_or(Vec3::ZERO, |p| p.flow.with_y(0.0));
        let mv = mv + (c.stance.push + flow) * dt;
        // So weit reichen in diesem Bild der Leib und die Füße, auch der nächste Schritt
        let wide =
            c.desc.radius * s + half.map_or(0.0, Vec3::length) + mv.length() + (c.vel.length() * 0.4).max(0.6 * s);
        let up = if c.stance.fly { c.vel.y } else { c.vy } * dt;
        let (low, high) = (c.step(s) * 1.4 + wide * 0.8 - up.min(0.0), c.desc.height * s + up.max(0.0));
        let mut foot = phys.footing(height.as_deref(), id);
        if c.solid || foot.void() {
            foot = foot.within(old - Vec3::new(wide, low, wide), old + Vec3::new(wide, high, wide));
        }
        let mut m = Mover::new(phys, foot, c.build(id, s), c, s);
        if pool.is_some() {
            // Das Wasser trägt mit: Eine steile Böschung hält kein Tier davon ab, wieder an Land zu gehen
            m.flat = m.flat.min(0.4);
        }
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
        let (fell, swam) = (c.vy, c.stance.float);
        // Wer schwimmt, dessen Füße zieht flacher Grund nicht zu sich hinunter
        p = m.go(&mut c.stance, c.grounded && !swam, p, mv);
        p = match &pool {
            pool if c.stance.fly => m.fly(c, p, pool.as_ref(), dt),
            Some(pool) if m.afloat(c, p, pool) => m.float(c, p, pool, dt),
            _ => {
                c.stance.float = false;
                m.fall(c, p, dt)
            }
        };
        if let Some(half) = half.filter(|_| foot.near && c.solid && c.grounded) {
            p += long::ends(phys, &foot, &m.build, p, half, dt);
        }
        let d = p - from;
        // Stufen federt der Körper ab. Reines Gelände hat keine, und aus der Ferne sieht es niemand.
        let firm = was && c.grounded && !c.stance.float;
        let (jump, aim) = if firm && foot.near && eye.distance(p) < pose::FINE * s {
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
        let stuck = foot.near && c.grounded && c.wish().length() > 0.3 && got < 0.1 * c.wish().length() * dt;
        c.stance.stuck = if stuck { c.stance.stuck + dt } else { 0.0 };
        c.stance.climb -= dt;
        if c.stance.stuck > 0.5 {
            c.stance.stuck = 0.0;
            c.stance.climb = if m.enclosed(&c.stance, p) { 1.2 } else { 0.0 };
        }
        c.stance.last = p;
        (e.pos, e.rot) = (p, Quat::from_rotation_y(c.yaw.to_radians()));
        let near = foot.near;
        if let Some(pool) = pool.filter(|_| c.stance.float && !swam && fell < -2.0) {
            let (at, size) = (p.with_y(pool.line + c.draft(s).unwrap_or(0.0)), c.desc.radius * s * 2.0);
            self.plunge(id, at, -fell, size);
        }
        (near, if dt > 1e-5 { (p - old) / dt } else { Vec3::ZERO })
    }
}
/// Freier Körper: folgt seiner Linie, statt zu laufen
fn glide(e: &mut Entity, dt: f32, wind: Vec3) {
    let c = e.char.as_mut().unwrap();
    let first = c.anim.is_fresh();
    // Ohne Linie geht er den Weg seiner Aufnahme
    let root = c.anim.advance(if c.frozen && !first { 0.0 } else { dt }) * e.scale.x * c.root_scale;
    if c.anim.line.at.is_empty() && root != Vec3::ZERO {
        e.pos += Quat::from_rotation_y(c.yaw.to_radians()) * root;
    }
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

//! Am Seil: klettern, schwingen, an der Wand abseilen, an einem geworfenen Haken davonfliegen. Die Figur ist ein
//! schweres Gewicht an einem gespannten Seil, der Stick gibt im richtigen Takt Schwung.
mod grip;
mod top;

use super::{
    Ask, Go,
    cord::{Cord, Load},
    ctx::{Ctx, Me, damp, dir_of, level, stand, yaw_of},
    jump::GRAVITY,
    limb::Limbs,
};
use crate::{anim::Rock, phys::Blob};
use glam::{Quat, Vec3};

const UP: f32 = 0.85;
const DOWN: f32 = 1.5;
/// Schwung aus den Beinen, m/s²
const PUMP: f32 = 4.4;
/// Abstand der Hüfte von der Wand beim Abseilen
const WALL: f32 = 0.60;
/// Die obere Hand greift so viel höher als die untere
const APART: f32 = 0.22;

#[derive(Clone, Debug)]
pub struct Swing {
    pub id: u32,
    /// Meter vom Anfang des Seils bis zu den Händen
    s: f32,
    hand: Vec3,
    v: Vec3,
    face: Vec3,
    /// Schwingt oder klettert der Stick?
    swings: bool,
    /// So lange holt sie schon keinen Schwung mehr
    lazy: f32,
    /// Wand vor den Füßen
    wall: Option<Vec3>,
    /// Stehen die Füße an der Wand?
    treads: bool,
    /// Griffe der Hände, Meter vom Anfang
    at: [f32; 2],
    pub t: f32,
    /// Haken fliegt noch: Sekunden seit dem Wurf und seine Flugzeit
    throw: Option<(f32, f32)>,
    /// So viel wird noch eingeholt oder nachgelassen
    reel: f32,
    /// Tempo am Seil hinab
    pace: f32,
    up: Vec3,
    /// Abstand der Hüfte von der Wand
    gap: f32,
    /// Punkt auf dieser Wand
    front: Vec3,
    size: f32,
}
fn cord<'a>(id: u32, cx: &Ctx<'a>) -> Option<&'a Cord> {
    cx.w.get(id).and_then(|e| e.rope.as_deref())
}

impl Swing {
    /// Ein Seil in Reichweite der Hände
    pub fn near(me: &Me, reach: f32, cx: &Ctx) -> Option<Self> {
        let s = cx.s;
        let hand = me.pos + Vec3::Y * 1.55 * s + dir_of(me.yaw) * 0.25 * s;
        let all = cx.w.entities.iter().filter_map(|e| Some((e.id, e.rope.as_deref()?)));
        let (id, c, at) = all.filter(|(_, c)| c.desc.climb && c.desc.end.is_none()).find_map(|(id, c)| {
            let (far, at) = c.nearest(hand);
            (far < reach * s && at > 0.5 * s).then_some((id, c, at))
        })?;
        let at = at.min(c.len - 0.15);
        Some(Self::new(id, at, c.at(at), me, level(me.vel).length() > 2.2 * s))
    }
    fn new(id: u32, s: f32, hand: Vec3, me: &Me, swings: bool) -> Self {
        let face = dir_of(me.yaw);
        let v = if me.grounded { me.vel * 0.3 } else { me.vel };
        let (at, up) = ([s, s - APART * me.s], Vec3::Y);
        Self {
            id,
            s,
            hand,
            v,
            face,
            swings,
            lazy: 0.0,
            wall: None,
            treads: false,
            at,
            t: 0.0,
            throw: None,
            reel: 0.0,
            pace: 0.0,
            up,
            gap: 9.0,
            front: hand,
            size: me.s,
        }
    }
    /// Haken an den Anfang dieses Seils werfen und sich daran wegschwingen
    pub fn grapple(me: &Me, id: u32, cx: &Ctx) -> Option<Self> {
        let s = cx.s;
        let c = cord(id, cx)?;
        let anchor = c.p[0];
        let hand = me.pos + (Vec3::Y * 1.45 + dir_of(me.yaw) * 0.3) * s;
        let far = anchor.distance(hand);
        if far > c.len - 0.3 {
            return None;
        }
        let mut r = Self::new(id, far, hand, me, true);
        let grounded = me.grounded;
        r.v = me.vel;
        r.throw = Some((0.0, 0.16 + far / (38.0 * s)));
        r.reel = -(far * 0.22).min(2.6 * s) - if grounded { 0.6 * s } else { 0.0 };
        Some(r)
    }
    pub fn rock(&self) -> Option<Rock> {
        let n = level(self.wall?).try_normalize()?;
        Some(Rock { p: self.front, n, top: 1e9, deep: 9.0 })
    }
    pub fn braced(&self) -> bool {
        self.wall.is_some()
    }
    pub fn clip(&self) -> &'static str {
        match (self.throw, self.wall) {
            (Some(_), _) => "tr_throw",
            (_, Some(_)) => "tr_hang",
            _ if self.v.length() > 2.0 => "tr_swing",
            _ => "tr_rope",
        }
    }
    pub fn load(&self) -> Option<(u32, Load)> {
        let throw = self.throw.map(|(t, all)| t / all);
        let foot = (throw.is_none() && self.wall.is_none()).then(|| self.hand - self.up * self.long());
        Some((self.id, Load { s: self.s, hand: self.hand, foot, throw }))
    }
    /// Von den Händen bis zu den Füßen
    fn long(&self) -> f32 {
        1.36 * self.size
    }
    pub fn run(&mut self, me: &mut Me, limbs: &mut Limbs, ask: &Ask, cx: &Ctx) -> (Quat, Option<Go>) {
        let (s, dt) = (cx.s, cx.dt);
        let Some(c) = cord(self.id, cx) else { return (Quat::IDENTITY, Some(Go::Fall(self.v))) };
        let anchor = cx.w.get(self.id).map_or(c.p[0], |e| e.pos);
        self.t += dt;
        if self.throw.is_some() {
            return self.wait(me, limbs, anchor, cx);
        }
        // Hand über Hand: Weiter geht es erst, wenn die obere nachkommt
        let slow = |up: f32| limbs.brake(2, Vec3::Y * up, me);
        self.climb(ask, c.len, (s, dt), slow);
        self.feel_wall(me, cx);
        let old = self.hand;
        self.fall(anchor, ask, s, dt);
        // Der Leib stößt an, bevor es die Hände tun
        let blob = Blob { half: Vec3::Y * 0.42 * s, radius: 0.24 * s };
        let mid = me.pos + Vec3::Y * 0.95 * s;
        let moved = self.hand - old;
        let (to, hit) = cx.feel.drift(&blob, mid, moved);
        if let Some(n) = hit {
            self.hand += to - mid - moved;
            self.v -= n * self.v.dot(n).min(0.0) * 1.15;
        }
        let along = (anchor - self.hand).normalize_or(Vec3::Y);
        let up = match self.wall {
            Some(n) => (Vec3::Y + level(n) * 0.42).normalize(),
            None => along.lerp(Vec3::Y, 0.2).normalize_or(Vec3::Y),
        };
        self.up = self.up.lerp(up, damp(10.0, dt)).normalize_or(Vec3::Y);
        self.turn(ask, dt, s);
        let body = stand(self.face, self.up);
        let hips = self.hand - self.up * 0.70 * s - body * Vec3::NEG_Z * 0.21 * s;
        let goal = hips - Vec3::Y * 0.96 * s;
        me.vel = self.v;
        me.pos = me.pos + self.hand - old + (goal - me.pos - self.hand + old) * damp(13.0, dt);
        me.yaw = yaw_of(self.face);
        self.hands(limbs, anchor, self.hand - old, s);
        self.feet(me, limbs, body, self.hand - old, cx);
        if self.wall.is_some() {
            limbs.strain(me);
        }
        (body, self.leave(me, ask, anchor, cx))
    }
    /// Auf den Haken warten: frei fallen oder stehen, der Arm zeigt dorthin
    fn wait(&mut self, me: &mut Me, limbs: &mut Limbs, anchor: Vec3, cx: &Ctx) -> (Quat, Option<Go>) {
        let (s, dt) = (cx.s, cx.dt);
        let (t, all) = self.throw.unwrap();
        self.throw = (t + dt < all).then_some((t + dt, all));
        self.v.y -= GRAVITY * dt;
        let blob = Blob { half: Vec3::Y * 0.6 * s, radius: 0.28 * s };
        let mid = Vec3::Y * 0.9 * s;
        let (to, hit) = cx.feel.drift(&blob, me.pos + mid, self.v * dt);
        if hit.is_some() {
            self.v = (to - mid - me.pos) / dt;
        }
        me.pos = to - mid;
        me.vel = self.v;
        let d = level(anchor - me.pos).normalize_or(self.face);
        self.face = self.face.lerp(d, damp(12.0, dt)).normalize_or(d);
        me.yaw = yaw_of(self.face);
        limbs.free(0.15);
        self.hand = me.pos + (Vec3::Y * 1.5 + self.face * 0.38 + self.face.cross(Vec3::Y) * 0.16) * s;
        if self.throw.is_none() {
            self.s = anchor.distance(self.hand).max(0.6 * s);
            self.at = [self.s, self.s - APART * s];
        }
        (stand(self.face, Vec3::Y), None)
    }
    fn climb(&mut self, ask: &Ask, len: f32, (s, dt): (f32, f32), slow: impl Fn(f32) -> f32) {
        // Schwung holt sie nur mit gedrückter Lauftaste. Der Anlauf trägt sie noch ein Stück
        self.lazy = if ask.fast { 0.0 } else { self.lazy + dt };
        self.swings = (ask.fast && ask.way().length() > 0.3) || (self.swings && self.lazy < 0.6);
        let mut v = 0.0;
        if !self.swings {
            v = if ask.y > 0.2 {
                -UP * ask.y
            } else if ask.y < -0.2 {
                -DOWN * ask.y
            } else {
                0.0
            };
        }
        v += f32::from(ask.sink) * DOWN - f32::from(ask.rise) * UP;
        self.pace += (v * slow(-v) - self.pace) * damp(14.0, dt);
        let mut d = self.pace * s * dt;
        if self.reel != 0.0 {
            let step = self.reel.signum() * self.reel.abs().min(5.5 * s * dt);
            self.reel -= step;
            d += step;
            // Der Haken holt das Seil ein, die Hände bleiben dabei, wo sie es halten
            self.at.iter_mut().for_each(|a| *a += step);
        }
        self.s = (self.s + d).clamp(0.55 * s, (len - 0.12).max(0.6 * s));
    }
    /// Steht vor den Füßen eine Wand, geht sie an ihr
    fn feel_wall(&mut self, me: &Me, cx: &Ctx) {
        let s = cx.s;
        let hips = me.pos + Vec3::Y * 0.75 * s;
        let reach = if self.wall.is_some() { 1.35 } else { 0.95 } * s;
        let dir = self.wall.map_or(self.face, |n| -level(n).normalize_or(-self.face));
        let hit = cx.feel.ray(hips, dir, reach).filter(|h| h.normal.y.abs() < 0.55);
        let calm = self.v.length() < if self.wall.is_some() { 6.0 } else { 3.2 } * s;
        self.gap = hit.as_ref().map_or(9.0, |h| h.dist);
        self.front = hit.as_ref().map_or(self.front, |h| h.pos);
        self.wall = hit.filter(|_| calm).map(|h| h.normal);
    }
    /// Pendel mit straffem Seil
    fn fall(&mut self, anchor: Vec3, ask: &Ask, s: f32, dt: f32) {
        const PARTS: usize = 4;
        let h = dt / PARTS as f32;
        let way = ask.way();
        for _ in 0..PARTS {
            let mut a = Vec3::NEG_Y * GRAVITY;
            if let Some(n) = self.wall {
                // Die Beine drücken sich ab und gehen seitwärts
                let n = level(n).normalize_or(-self.face);
                let r = Vec3::Y.cross(n);
                let gap = self.gap - WALL * s;
                a += n * (-gap * 60.0 - self.v.dot(n) * 9.0).clamp(-30.0, 60.0 * f32::from(self.gap < 1.2 * s));
                a += r * (ask.side(r) * 1.6 * s - self.v.dot(r)) * 6.0;
            } else if self.swings && way.length() > 0.2 {
                let d = way.normalize();
                let beat = if self.v.dot(d) > -0.25 * s { 1.0 } else { 0.25 };
                a += way * PUMP * s * beat;
            }
            self.v = (self.v + a * h) * (-if self.swings { 0.10 } else { 1.1 } * h).exp();
            self.hand += self.v * h;
            let d = self.hand - anchor;
            let len = d.length();
            if len > self.s {
                let n = d / len;
                self.hand = anchor + n * self.s;
                self.v -= n * self.v.dot(n).max(0.0);
            }
        }
    }
    fn turn(&mut self, ask: &Ask, dt: f32, s: f32) {
        let fast = level(self.v);
        let to = match self.wall {
            Some(n) => -level(n),
            None if self.swings && fast.length() > 1.6 * s && fast.dot(self.face) > -0.2 * fast.length() => fast,
            None if ask.way().length() > 0.3 && self.swings => ask.way(),
            None => self.face,
        };
        self.face = self.face.lerp(to.normalize_or(self.face), damp(5.0, dt)).normalize_or(self.face);
    }
    fn leave(&mut self, me: &mut Me, ask: &Ask, anchor: Vec3, cx: &Ctx) -> Option<Go> {
        let s = cx.s;
        if self.t < 0.2 {
            return None;
        }
        if ask.drop {
            return Some(Go::Fall(self.v));
        }
        if ask.jump {
            if let Some(n) = self.wall.filter(|n| !ask.away(level(*n))) {
                // Abstoßen und dabei ein Stück hinab
                self.v += level(n).normalize_or_zero() * 3.4 * s;
                self.reel += if ask.y < -0.2 { 1.9 * s } else { 0.0 };
                self.wall = None;
                return None;
            }
            let way = ask.way() * 1.2 * s;
            return Some(Go::Jump(self.v * 1.05 + way + Vec3::Y * 3.6 * s));
        }
        let low = cx.floor(me.pos + Vec3::Y * 0.4 * s, 0.45 * s);
        if (ask.y < -0.2 || self.t > 1.0) && !self.swings && low.is_some_and(|f| f.1.y > 0.7) {
            me.pos = low.unwrap().0;
            return Some(Go::Walk(Vec3::ZERO));
        }
        // Oben: auf die Kante, an der das Seil hängt
        if ask.y > 0.2 && !self.swings && anchor.y - me.pos.y < 2.6 * s {
            let dir = self.wall.map_or(self.face, |n| -level(n).normalize_or(-self.face));
            let l = cx.lips(me.pos, dir, 1.0 * s, 1.9 * s, 1.2 * s).pop()?;
            let room = cx.shelf(me, &l).room?;
            let w = cx.mantle(me, &l, room, "climb_up");
            return w.clear(cx, 0.4).then(|| Go::Way(Box::new(w)));
        }
        None
    }
}

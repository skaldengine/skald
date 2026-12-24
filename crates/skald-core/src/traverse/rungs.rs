//! Leitern: Hände und Füße gehen im Kreuzgang von Sprosse zu Sprosse.
use super::{
    Ask, Go,
    ctx::{Ctx, FLING, Me, damp, level, stand, yaw_of},
    limb::{FOOT, LEFT, Limbs, RIGHT},
    way::{Then, Way, flat_grip, sole_grip},
};
use crate::{anim::Grip, phys::Moved, world::CLIMB};
use glam::{Quat, Vec3};
use skald_scene::LadderDesc;

const PACE: f32 = 0.95;
/// Abstand der Hüfte von den Sprossen
const OFF: f32 = 0.40;
/// Höhe von Händen und Füßen über den Sohlen
const REST: [f32; 4] = [1.62, 1.62, 0.28, 0.28];

#[derive(Clone, Debug)]
pub struct Rungs {
    pub(super) id: u32,
    /// Höhe der Sohlen entlang der Leiter
    pub(super) h: f32,
    pub(super) v: f32,
    pub t: f32,
    /// Sprosse, an der jedes Glied ist
    at: [i32; 4],
    /// Lage der Leiter im letzten Bild, und ihr Tempo: Sie kann an etwas Fahrendem hängen
    was: Option<(Vec3, Quat)>,
    pub ride: Vec3,
}
/// Lage einer Leiter in der Welt
struct Place {
    base: Vec3,
    rot: Quat,
    up: Vec3,
    n: Vec3,
    d: LadderDesc,
}
impl Place {
    fn of(id: u32, cx: &Ctx) -> Option<Self> {
        let e = cx.w.get(id)?;
        let mut d = e.ladder.clone()?;
        for v in [&mut d.height, &mut d.step, &mut d.first] {
            *v *= e.scale.y;
        }
        d.step = d.step.max(0.05);
        d.width *= e.scale.x;
        d.round *= e.scale.x;
        Some(Self { base: e.pos, rot: e.rot, up: e.rot * Vec3::Y, n: e.rot * Vec3::NEG_Z, d })
    }
    fn right(&self) -> Vec3 {
        self.up.cross(self.n)
    }
    /// Hier stehen die Sohlen, wenn sie `h` hoch ist
    fn feet(&self, h: f32, s: f32) -> Vec3 {
        self.base + self.up * h + self.n * OFF * s
    }
    fn count(&self) -> i32 {
        ((self.d.height - self.d.first) / self.d.step).floor() as i32
    }
    fn rung(&self, k: i32) -> Vec3 {
        self.base + self.up * (self.d.first + k as f32 * self.d.step)
    }
}
/// Alle Leitern der Szene
fn all<'a>(cx: &'a Ctx) -> impl Iterator<Item = (u32, Place)> + 'a {
    cx.w.entities.of(CLIMB).filter(|e| e.ladder.is_some()).filter_map(|e| Some((e.id, Place::of(e.id, cx)?)))
}

impl Rungs {
    pub fn at(id: u32, h: f32, cx: &Ctx) -> Option<Self> {
        Place::of(id, cx).map(|_| Self::new(id, h))
    }
    fn new(id: u32, h: f32) -> Self {
        Self { id, h, v: 0.0, t: 0.0, at: [-9; 4], was: None, ride: Vec3::ZERO }
    }
    /// Eine Leiter, in die sie gerade hineinläuft oder -springt
    pub fn near(me: &Me, dir: Vec3, jump: bool, cx: &Ctx) -> Option<Self> {
        let s = cx.s;
        let reach = if jump { 0.95 } else { 0.55 } * s;
        all(cx).find_map(|(id, p)| {
            let d = me.pos - p.base;
            let h = d.dot(p.up);
            let (off, side) = ((d - p.up * h).dot(p.n), d.dot(p.right()));
            let low = if jump { -1.3 } else { -0.4 } * s;
            let fits = (-0.05..reach).contains(&off) && side.abs() < 0.42 * s && h > low && h < p.d.height - 0.8 * s;
            let lies = p.up.y > 0.35 && level(p.n).normalize_or_zero().dot(dir) < -0.5;
            (fits && lies).then(|| Self::new(id, h.max(0.0)))
        })
    }
    /// Oben an der Leiter: umdrehen und hinuntersteigen
    pub fn from_top(me: &Me, dir: Vec3, cx: &Ctx) -> Option<Way> {
        let s = cx.s;
        let (id, p) = all(cx).find(|(_, p)| {
            let d = me.pos - p.base;
            let h = d.dot(p.up);
            let off = (d - p.up * h).dot(p.n);
            let edge = h > 1.4 * s && h < p.d.height + 0.3 * s && (-1.6 * s..0.1 * s).contains(&off);
            edge && d.dot(p.right()).abs() < 0.5 * s && level(p.n).normalize_or_zero().dot(dir) > 0.4
        })?;
        let top = (me.pos - p.base).dot(p.up);
        let h = (top - 1.25 * s).max(0.0);
        let face = yaw_of(level(-p.n));
        let edge = p.base + p.up * top;
        let mut w = Way::new("climb_on", "tr_mantle", me, face, Then::Ladder(id, h));
        w.floor = f32::MIN;
        w = w.to(0.34, edge - p.n * 0.06 * s - Vec3::Y * 0.30 * s, 26.0);
        w = w.to(0.36, p.feet(top - 0.75 * s, s), 14.0).to(0.24, p.feet(h, s), 0.0);
        let r = p.right();
        for (k, x) in [(LEFT, -0.2), (RIGHT, 0.2)] {
            let palm = flat_grip(edge - p.n * 0.10 * s + r * x * s, Vec3::Y, -p.n);
            w = w.grab(0.16, k, palm, 0, 0.14);
        }
        Some(w)
    }
    pub fn run(&mut self, me: &mut Me, limbs: &mut Limbs, ask: &Ask, cx: &Ctx) -> (Quat, Option<Go>) {
        let (s, dt) = (cx.s, cx.dt);
        let Some(p) = Place::of(self.id, cx) else { return (Quat::IDENTITY, Some(Go::Fall(Vec3::ZERO))) };
        self.t += dt;
        self.follow(&p, me, limbs, cx);
        let fast = if ask.fast { 1.55 } else { 1.0 };
        let want = if ask.y.abs() < 0.2 { 0.0 } else { ask.y * PACE * fast * s };
        self.v += (want - self.v) * damp(9.0, dt);
        let most = (p.d.height - 1.05 * s).max(0.0);
        let to = self.h + self.v * limbs.brake(4, p.up * self.v, me) * dt;
        self.h = to.clamp(0.0, most.max(self.h));
        // Von Sprosse zu Sprosse schwankt der Körper leicht über die Hand, die hält
        let sway = (self.h / p.d.step * std::f32::consts::PI).sin() * 0.025 * s;
        let goal = p.feet(self.h, s) + p.right() * sway;
        let k = if self.t < 0.35 { 14.0 } else { 26.0 };
        let old = me.pos;
        me.pos += (goal - me.pos) * damp(k, dt);
        me.vel = (me.pos - old) / dt;
        let face = level(-p.n);
        me.yaw = yaw_of(face);
        let body = stand(face, p.up.lerp(Vec3::Y, 0.4));
        self.place(&p, limbs, cx);
        limbs.strain(me);
        (body, self.leave(me, &p, ask, cx))
    }
    /// Die Leiter ist umgezogen: Figur und Griffe ziehen mit
    fn follow(&mut self, p: &Place, me: &mut Me, limbs: &mut Limbs, cx: &Ctx) {
        let now = (p.base, p.rot);
        self.ride = Vec3::ZERO;
        let Some(was) = self.was.replace(now).filter(|w| *w != now) else { return };
        let m = Moved::of(self.id, was, now);
        let to = m.carry(me.pos);
        self.ride = ((to - me.pos) / cx.dt).clamp_length_max(FLING);
        me.pos = to;
        // Hat sie einen eigenen Körper, sind die Griffe schon dort
        if cx.carry(self.id).is_none() {
            limbs.ride(&m);
        }
    }
    fn place(&mut self, p: &Place, limbs: &mut Limbs, cx: &Ctx) {
        let s = cx.s;
        let lead = (self.v / s * 0.22).clamp(-0.22, 0.26);
        for k in [1, 2, 0, 3] {
            // Links und rechts greifen verschiedene Sprossen, Hand und Fuß über Kreuz
            let odd = i32::from(k == 1 || k == 2);
            let want = (self.h + (REST[k] + lead) * s - p.d.first) / p.d.step;
            let mut n = ((want - odd as f32) * 0.5).round() as i32 * 2 + odd;
            while n > p.count() {
                n -= 2;
            }
            let low = n < 0;
            if n == self.at[k] || !limbs.may(k) {
                continue;
            }
            let r = p.right() * if k % 2 == 0 { -1.0 } else { 1.0 };
            let time = if self.t < 0.3 { 0.14 } else { (0.30 - 0.06 * self.v.abs() / s).max(0.18) };
            if k < FOOT {
                let at = p.rung(n.max(0)) + r * (p.d.width * 0.5 - 0.07 * s) + p.n * 0.012 * s;
                let g = Grip { at, out: p.n, up: p.up, bend: 96.0, round: p.d.round, w: 1.0 };
                limbs.0[k].reach(g, self.id, time, 0.05 * s);
            } else if low {
                // Unter der ersten Sprosse steht der Fuß am Boden
                let q = p.feet(0.0, s) - p.n * 0.12 * s + r * 0.12 * s;
                limbs.0[k].reach(sole_grip(q, Vec3::Y, p.n), 0, time, 0.05 * s);
            } else {
                let at = p.rung(n) + r * 0.11 * s + p.up * 0.02 * s + p.n * 0.02 * s;
                limbs.0[k].reach(sole_grip(at, p.up, p.n), self.id, time, 0.07 * s);
            }
            self.at[k] = n;
        }
    }
    fn leave(&self, me: &Me, p: &Place, ask: &Ask, cx: &Ctx) -> Option<Go> {
        let s = cx.s;
        if self.t < 0.25 {
            return None;
        }
        let out = level(p.n).normalize_or(Vec3::Z);
        if ask.jump {
            let to = if ask.way().length() > 0.3 { ask.way() } else { out };
            let to = to - out * to.dot(out).min(0.0) * 1.6;
            return Some(Go::Jump(to.normalize_or(out) * 3.6 * s + Vec3::Y * 3.6 * s));
        }
        if ask.drop {
            return Some(Go::Fall(out * 0.6 * s));
        }
        if ask.y < -0.2 && self.h < 0.02 {
            return Some(Go::Walk(Vec3::ZERO));
        }
        if ask.y > 0.2 {
            // Oben: auf die Kante dahinter
            let l = cx.lips(me.pos + p.n * 0.08 * s, -out, 1.0 * s, 1.78 * s, 1.1 * s).pop()?;
            let room = cx.shelf(me, &l).room?;
            let w = cx.mantle(me, &l, room, "climb_up");
            return w.clear(cx, 0.4).then(|| Go::Way(Box::new(w)));
        }
        None
    }
}

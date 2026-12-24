//! Im Wasser: vom Waten ins Schwimmen, an der Oberfläche kraulen oder auf der Stelle treten, tauchen in alle
//! Richtungen. Die Strömung trägt mit.
use super::{
    Ask, Go,
    ctx::{Ctx, Me, damp, dir_of, level, stand, wrap, yaw_of},
    way::Way,
};
use crate::{anim::Rock, phys::Blob};
use glam::{Quat, Vec3};

/// Ab dieser Wassertiefe schwimmt sie, und bei dieser steht sie wieder
const DEEP: f32 = 1.34;
const STAND: f32 = 1.16;
/// Hüfte unter dem Spiegel: beim Wassertreten, beim Kraulen
const TREAD: f32 = 0.55;
const CRAWL: f32 = 0.17;

#[derive(Clone, Debug)]
pub struct Swim {
    pub under: bool,
    /// Eigene Geschwindigkeit, ohne die Strömung
    pub(super) v: Vec3,
    /// Neigung nach vorn, 0 = aufrecht, 90 = flach
    pub(super) pitch: f32,
    pub(super) roll: f32,
    pub t: f32,
    /// Sekunden unter Wasser
    pub below: f32,
    /// Grund unter ihr
    pub floor: f32,
    /// Wand voraus, in die kein Armzug reicht
    pub front: Option<Rock>,
    pub(super) s: f32,
}
impl Swim {
    /// Ist es hier tief genug, und ist sie tief genug drin?
    pub fn enter(me: &Me, cx: &Ctx) -> Option<Self> {
        let s = cx.s;
        let w = cx.w.wet(me.pos)?;
        let sunk = w.y - me.pos.y;
        let ground = cx.floor(me.pos + Vec3::Y * 0.3 * s, 2.0 * s).map_or(-9e9, |f| f.0.y);
        (sunk > DEEP * s && w.y - ground > DEEP * s && sunk < 60.0).then(|| {
            // Wer hineinspringt, taucht ein und kommt wieder hoch
            let v = Vec3::new(me.vel.x * 0.6, me.vel.y * 0.45, me.vel.z * 0.6).clamp_length_max(6.0 * s);
            let deep = sunk > 2.4 * s;
            Self { under: deep, v, pitch: 0.0, roll: 0.0, t: 0.0, below: 0.0, floor: ground, front: None, s }
        })
    }
    /// Bewegung, Tempo der Animation und wie sehr Stoff schwebt
    pub fn look(&self) -> (&'static str, f32) {
        let v = self.v.length() / self.s;
        match self.under {
            true if v > 0.45 => ("tr_breast", (0.55 + v * 0.35).min(1.5)),
            true => ("tr_float", 1.0),
            false if v > 0.6 => ("tr_crawl", (0.45 + v * 0.36).min(1.5)),
            false => ("tr_tread", 1.0),
        }
    }
    pub fn run(&mut self, me: &mut Me, ask: &Ask, cx: &Ctx) -> (Quat, Option<Go>) {
        let (s, dt) = (cx.s, cx.dt);
        let hips = me.pos + Vec3::Y * 0.96 * s;
        let Some(w) = cx.w.wet(hips) else { return (Quat::IDENTITY, Some(Go::Fall(me.vel))) };
        self.t += dt;
        let depth = w.y - hips.y;
        self.below = if self.under { self.below + dt } else { 0.0 };
        self.steer(ask, depth, s, dt);
        let body = self.lie(me, dt);
        // Der liegende Leib stößt mit Kopf und Füßen an
        let blob = Blob { half: body * Vec3::Y * 0.52 * s, radius: 0.24 * s };
        let mid = hips + body * Vec3::Y * 0.05 * s;
        let way = (self.v + w.flow) * dt;
        let (to, hit) = cx.feel.drift(&blob, mid, way);
        if let Some(n) = hit {
            self.v -= n * self.v.dot(n).min(0.0);
        }
        me.pos += to - mid;
        // Aufrecht reichen die Beine tiefer: über dem Grund hebt sie sich, ehe die Füße hineingeraten
        self.floor = cx.floor(me.pos + Vec3::Y * 0.96 * s, 2.0 * s).map_or(f32::MIN, |f| f.0.y);
        let legs = (body * Vec3::Y).y.max(0.0) * 0.96 + 0.12;
        let lift = self.floor + (legs - 0.96) * s - me.pos.y;
        if lift > 0.0 {
            me.pos.y += lift * damp(12.0, dt);
            self.v.y = self.v.y.max(0.0);
        }
        me.vel = (to - mid) / dt;
        let ahead = cx.feel.ray(me.pos + Vec3::Y * 0.96 * s, dir_of(me.yaw), 1.35 * s);
        let ahead = ahead.filter(|h| h.normal.y.abs() < 0.75);
        self.front = ahead.map(|h| Rock { p: h.pos, n: h.normal, top: 1e9, deep: 9.0 });
        (body, self.leave(me, ask, w.y, cx))
    }
    fn steer(&mut self, ask: &Ask, depth: f32, s: f32, dt: f32) {
        let fast = if ask.fast { 1.55 } else { 1.0 };
        if !self.under {
            let way = ask.way();
            let go = way.length().min(1.0);
            let want = way * 1.55 * fast * s;
            self.v += (level(want) - level(self.v)) * damp(2.6, dt);
            // Auftrieb wie an einer Feder: je schneller, desto flacher liegt sie
            let flat = (level(self.v).length() / (1.3 * s)).min(1.0) * go.max(0.4);
            let to = TREAD + (CRAWL - TREAD) * flat;
            self.v.y += ((depth - to * s) * 26.0 - self.v.y * 6.5) * dt;
            if ask.drop || ask.sink {
                self.under = true;
                self.v.y = -1.9 * s;
            }
            return;
        }
        let ahead = ask.view.normalize_or(Vec3::NEG_Z) * ask.y + ask.right() * ask.x;
        let mut want = ahead.clamp_length_max(1.0);
        want.y += f32::from(ask.rise) - f32::from(ask.sink || ask.drop);
        let want = want.clamp_length_max(1.0) * 1.5 * fast * s;
        // Ohne Zug treibt sie langsam nach oben
        let float = if want.length() < 0.1 { Vec3::Y * 0.22 * s } else { Vec3::ZERO };
        self.v += (want + float - self.v) * damp(if self.t < 0.8 { 2.8 } else { 2.0 }, dt);
        if depth < TREAD * s && self.v.y > -0.3 * s {
            self.under = false;
        }
        if depth < CRAWL * s {
            self.v.y = self.v.y.min(0.0);
        }
    }
    /// Lage des Leibs: in Fahrt liegt er entlang seines Wegs, sonst richtet er sich auf
    fn lie(&mut self, me: &mut Me, dt: f32) -> Quat {
        let s = self.s;
        let speed = self.v.length() / s;
        let run = level(self.v);
        let old = me.yaw;
        if run.length() > 0.25 * s {
            let turn = wrap(yaw_of(run) - me.yaw);
            me.yaw += turn * damp(3.6, dt);
        }
        let bank = (wrap(me.yaw - old) / dt * 0.16).clamp(-24.0, 24.0);
        self.roll += (bank - self.roll) * damp(4.0, dt);
        let to = if self.under {
            let climb = self.v.y.atan2(run.length()).to_degrees();
            if speed > 0.35 { 90.0 - climb } else { 32.0 }
        } else {
            8.0 + 76.0 * ((speed - 0.35) / 0.8).clamp(0.0, 1.0)
        };
        self.pitch += ((to.clamp(0.0, 168.0) - self.pitch) * damp(4.2, dt)).clamp(-230.0 * dt, 230.0 * dt);
        let lie = Quat::from_axis_angle(dir_of(me.yaw).cross(Vec3::Y), -self.pitch.to_radians());
        stand(lie * dir_of(me.yaw), lie * Vec3::Y) * Quat::from_rotation_y(self.roll.to_radians())
    }
    fn leave(&self, me: &mut Me, ask: &Ask, y: f32, cx: &Ctx) -> Option<Go> {
        let s = cx.s;
        let way = ask.way();
        let dir = if way.length() > 0.2 { way.normalize() } else { dir_of(me.yaw) };
        // Seicht: Füße auf den Grund. Getaucht zählt nur, was unter ihr liegt, nicht das Dach über ihr
        let top = if self.under { me.pos.y + 0.7 * s } else { y + 0.3 * s };
        if let Some((p, n)) = cx.floor(me.pos.with_y(top), top - y + STAND * s)
            && n.y > 0.6
            && self.t > 0.3
            && (!self.under || self.v.y > -0.2)
        {
            me.pos = p;
            return Some(Go::Walk(level(self.v)));
        }
        if self.under || self.t < 0.3 {
            return None;
        }
        // Ein Ufer oder ein Steg in Reichweite: hinausziehen
        let push = way.length() > 0.5 && self.v.dot(dir) < 0.6 * s;
        if ask.jump || push {
            return cx.ashore(me, y, dir).map(|w| Go::Way(Box::new(w)));
        }
        None
    }
}
impl Ctx<'_> {
    /// Aus dem Wasser (Spiegel bei `y`) auf ein Ufer oder einen Steg in Richtung `dir`
    pub fn ashore(&self, me: &Me, y: f32, dir: Vec3) -> Option<Way> {
        let s = self.s;
        let from = me.pos.with_y(y - 1.44 * s) - dir * 0.1 * s;
        let l = self.lips(from, dir, 1.3 * s, 2.5 * s, 1.05 * s).into_iter().next()?;
        let w = self.mantle(me, &l, self.shelf(me, &l).room?, "climb_out");
        w.clear(self, 0.35).then_some(w)
    }
}

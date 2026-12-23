//! Körper in 2D: Läufer, Festes, Loses und Auslöser. Erst zieht um, was fest ist, dann gehen die Läufer, dann fällt
//! das Lose, zuletzt melden die Auslöser, wer hineinging. Wer sich überdeckt, findet `meet.rs`.
use super::Plane;
use crate::world::{Entity, Event, World};
use anyhow::{Context, Result};
use glam::{Quat, Vec2};
use skald_scene::flat2d::{BodyDesc, BodyKind, JointDesc, Mover, solid::Solid};
use std::collections::BTreeSet;

#[derive(Clone)]
pub struct Body2 {
    pub desc: BodyDesc,
    /// Nur Läufer
    pub mover: Option<Mover>,
    pub on: bool,
    /// Über das Netz geführt: Hier steht er nur da, wo ihn der Server hat
    pub led: bool,
    /// Anteil unter Wasser
    pub wet: f32,
    /// Wer gerade in diesem Auslöser steht
    pub(super) inside: BTreeSet<u32>,
    /// Wo er zuletzt stand. Ist er woanders, hat ihn ein Skript versetzt
    last: (Vec2, f32),
}
impl Body2 {
    fn new(d: &BodyDesc, scale: Vec2, top_down: bool) -> Self {
        let mover = (d.kind == BodyKind::Mover).then(|| {
            let m = Mover::new(d.half(scale));
            Mover { corner: d.corner, step: d.step, top_down, ..m }
        });
        Self { desc: d.clone(), mover, on: true, led: false, wet: 0.0, inside: BTreeSet::new(), last: (Vec2::MAX, 0.0) }
    }
}
/// Drehung in der Bildebene
pub fn angle(q: Quat) -> f32 {
    2.0 * q.z.atan2(q.w)
}
impl Entity {
    /// Bewegt sich von selbst und hängt an nichts
    pub fn is_free2(&self) -> bool {
        self.body2.as_ref().is_some_and(|b| matches!(b.desc.kind, BodyKind::Mover | BodyKind::Loose))
    }
    /// Unterste linke und oberste rechte Ecke seines Körpers
    pub fn box2(&self) -> Option<(Vec2, Vec2)> {
        let b = self.body2.as_ref()?;
        let (h, m) = (b.desc.half(self.scale.truncate()), b.desc.mid(self.scale.truncate()));
        let at = self.pos.truncate() + m;
        Some((at - h, at + h))
    }
}

impl World {
    pub(super) fn embody2(&mut self, id: u32, d: &BodyDesc) -> Result<()> {
        d.check()?;
        let p = self.flat.as_mut().context("body only works in a 2D scene, one with a [canvas]")?;
        let i = self.entities.at(id).context("the entity is gone")?;
        let e = &mut self.entities[i];
        let (at, a, scale) = (e.pos.truncate(), angle(e.rot), e.scale.truncate());
        if d.kind != BodyKind::Trigger {
            p.space.add(id, d, at, a, scale, d.kind == BodyKind::Loose);
        }
        e.body2 = Some(Box::new(Body2::new(d, scale, p.desc.canvas.gravity == 0.0)));
        Ok(())
    }
    /// Körper an- und abschalten
    pub fn body_on(&mut self, id: u32, on: bool) {
        let Some(p) = &mut self.flat else { return };
        let Some(i) = self.entities.at(id) else { return };
        let e = &mut self.entities[i];
        let Some(b) = &mut e.body2 else { return };
        if b.on != on {
            b.on = on;
            let (at, a, scale) = (e.pos.truncate(), angle(e.rot), e.scale.truncate());
            let loose = b.desc.kind == BodyKind::Loose && !b.led;
            match on && b.desc.kind != BodyKind::Trigger {
                true => p.space.add(id, &b.desc, at, a, scale, loose),
                false => p.space.remove(id),
            }
        }
    }
    /// Bewegt ihn von jetzt an nur der Server, oder wieder er selbst?
    pub fn lead2(&mut self, id: u32, led: bool) {
        let Some(b) = self.get_mut(id).and_then(|e| e.body2.as_mut()).filter(|b| b.led != led) else { return };
        b.led = led;
        if b.desc.kind == BodyKind::Loose
            && let Some(p) = &mut self.flat
        {
            p.space.set_loose(id, !led);
        }
    }
    pub fn join2(&mut self, j: &JointDesc) -> Result<()> {
        j.check()?;
        let id = |n: &str| self.find(n).with_context(|| format!("joint: there is no entity '{n}'"));
        let ids = [id(&j.a)?, if j.b.is_empty() { 0 } else { id(&j.b)? }];
        self.flat.as_mut().context("joints of this kind only work in 2D scenes")?.space.join(j, ids)
    }
    /// Anstoßen: Geschwindigkeit dazu, Lose auch mit Drehung in Bogenmaß je Sekunde
    pub fn push2(&mut self, id: u32, by: Vec2, spin: f32) {
        let body = self.entities.at(id).and_then(|i| self.entities[i].body2.as_mut());
        match (body.and_then(|b| b.mover.as_mut()), &mut self.flat) {
            (Some(m), _) => m.vel += by,
            (None, Some(p)) => p.space.push(id, by, spin),
            _ => {}
        }
    }
    pub fn vel2(&self, id: u32) -> Option<Vec2> {
        let b = self.get(id)?.body2.as_ref()?;
        Some(b.mover.as_ref().map_or_else(|| self.flat.as_ref().map_or(Vec2::ZERO, |p| p.space.vel(id)), |m| m.vel))
    }
    pub fn set_vel2(&mut self, id: u32, v: Vec2) {
        let body = self.entities.at(id).and_then(|i| self.entities[i].body2.as_mut());
        match (body.and_then(|b| b.mover.as_mut()), &mut self.flat) {
            (Some(m), _) => m.vel = v,
            (None, Some(p)) => p.space.set_vel(id, v),
            _ => {}
        }
    }

    pub(super) fn step_bodies(&mut self) {
        let Some(mut p) = self.flat.take() else { return };
        p.renew();
        let dt = self.dt.max(1e-5);
        self.lay_live(&mut p, dt);
        self.step_pools(&mut p, dt);
        self.walk2(&mut p, dt);
        self.apart(&p);
        self.fall2(&mut p, dt);
        self.flat = Some(p);
        self.triggers();
    }
    /// Feste Dinge und lose Körper dort, wo sie jetzt sind
    fn lay_live(&self, p: &mut Plane, dt: f32) {
        let mut live: Vec<Solid> = vec![];
        for e in &self.entities {
            let Some(b) = e.body2.as_ref().filter(|b| b.on && b.desc.kind == BodyKind::Solid) else { continue };
            let (a, c) = e.box2().unwrap();
            let by = (e.pos - e.prev.w_axis.truncate()).truncate();
            // Ein Sprung ist keine Fahrt
            let drift = if by.length() < 2.0 { by } else { Vec2::ZERO };
            live.push(Solid { one_way: b.desc.one_way, owner: e.id, drift, ..Solid::rect(a, c) });
        }
        live.extend(p.space.boxes(dt));
        p.stage.solids.live = live;
    }
    fn walk2(&mut self, p: &mut Plane, dt: f32) {
        let g = p.desc.canvas.gravity;
        for e in &mut self.entities {
            let (id, scale) = (e.id, e.scale.truncate());
            let Some(b) = e.body2.as_mut().filter(|b| b.on && !b.led) else { continue };
            let (mid, pull) = (b.desc.mid(scale), g * b.desc.gravity);
            let Some(m) = &mut b.mover else { continue };
            (m.half, m.top_down) = (b.desc.half(scale), g == 0.0);
            let (was, fell) = (m.ground, m.vel.y);
            m.vel.y -= if m.top_down { 0.0 } else { pull * dt };
            let at = m.step(&p.stage.solids, e.pos.truncate() + mid, id, dt) - mid;
            e.pos = at.extend(e.pos.z);
            let mut tell = |kind, value| {
                self.events.push(Event::Note { kind, who: id, by: 0, pos: e.pos, name: String::new(), value })
            };
            if m.ground && !was {
                tell("land", -fell);
            }
            if m.crushed {
                tell("crushed", 0.0);
            }
        }
    }
    /// Lose Körper fallen. Alles andere ist für sie eine Wand
    fn fall2(&mut self, p: &mut Plane, dt: f32) {
        p.space.set_gravity(p.desc.canvas.gravity);
        let loose = p.space.any_loose();
        for e in &mut self.entities {
            let (at, a, scale) = (e.pos.truncate(), angle(e.rot), e.scale.truncate());
            let Some(b) = e.body2.as_mut().filter(|b| b.on && b.desc.kind != BodyKind::Trigger) else { continue };
            if loose {
                p.space.refit(e.id, &b.desc, scale);
            }
            if b.last != (at, a) {
                p.space.place(e.id, at, a);
                b.last = (at, a);
            }
        }
        let all = &mut self.entities;
        p.space.step(dt, |id, at, a| {
            let Some(i) = all.at(id) else { return };
            let e = &mut all[i];
            (e.pos, e.rot) = (at.extend(e.pos.z), Quat::from_rotation_z(a));
            if let Some(b) = &mut e.body2 {
                b.last = (at, angle(e.rot));
            }
        });
    }
    /// Strahl durch Karten und Körper: Ort, Richtung der Fläche, Entfernung, Ding
    pub fn ray2(&self, from: Vec2, dir: Vec2, max: f32, but: u32) -> Option<(Vec2, Vec2, f32, u32)> {
        let p = self.flat.as_ref()?;
        // `math.huge` ist erlaubt, aber mit unendlich lässt sich nicht rechnen
        let max = max.min(1e5);
        let by = dir.normalize_or_zero() * max;
        let a = p.stage.solids.ray(from, by, true, but);
        let b = p.space.ray(from, by, but);
        let (t, n, id) = [a, b].into_iter().flatten().min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some((from + by * t, n, t * max, id))
    }
    /// Alle Dinge mit einem Körper in diesem Rechteck
    pub fn within(&self, lo: Vec2, hi: Vec2, tag: Option<&str>) -> Vec<u32> {
        let on = |e: &&Entity| {
            let hit = match e.box2() {
                Some((a, b)) => a.x < hi.x && b.x > lo.x && a.y < hi.y && b.y > lo.y,
                None => e.pos.x > lo.x && e.pos.x < hi.x && e.pos.y > lo.y && e.pos.y < hi.y,
            };
            hit && tag.is_none_or(|t| e.tags.iter().any(|n| n == t))
        };
        self.entities.iter().filter(on).map(|e| e.id).collect()
    }
}

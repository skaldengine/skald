//! Körper in 2D: Läufer, Festes, Loses und Auslöser. Erst zieht um, was fest ist, dann gehen die Läufer, dann fällt
//! das Lose, zuletzt melden die Auslöser, wer hineinging.
use super::Plane;
use crate::world::{Entity, Event, World};
use anyhow::{Context, Result};
use glam::{Quat, Vec2};
use skald_scene::flat2d::{BodyDesc, BodyKind, BodyShape, JointDesc, Mover, solid::Solid};
use std::collections::BTreeSet;

#[derive(Clone)]
pub struct Body2 {
    pub desc: BodyDesc,
    /// Nur Läufer
    pub mover: Option<Mover>,
    pub on: bool,
    /// Anteil unter Wasser
    pub wet: f32,
    /// Wer gerade in diesem Auslöser steht
    inside: BTreeSet<u32>,
    /// Wo er zuletzt stand. Ist er woanders, hat ihn ein Skript versetzt
    last: (Vec2, f32),
}
impl Body2 {
    fn new(d: &BodyDesc, scale: Vec2, top_down: bool) -> Self {
        let mover = (d.kind == BodyKind::Mover).then(|| {
            let m = Mover::new(d.half(scale));
            Mover { corner: d.corner, step: d.step, top_down, ..m }
        });
        Self { desc: d.clone(), mover, on: true, wet: 0.0, inside: BTreeSet::new(), last: (Vec2::MAX, 0.0) }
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
        let i = self.entities.binary_search_by_key(&id, |e| e.id).ok().context("the entity is gone")?;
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
        let Ok(i) = self.entities.binary_search_by_key(&id, |e| e.id) else { return };
        let e = &mut self.entities[i];
        let Some(b) = &mut e.body2 else { return };
        if b.on != on {
            b.on = on;
            let (at, a, scale) = (e.pos.truncate(), angle(e.rot), e.scale.truncate());
            match on && b.desc.kind != BodyKind::Trigger {
                true => p.space.add(id, &b.desc, at, a, scale, b.desc.kind == BodyKind::Loose),
                false => p.space.remove(id),
            }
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
        let i = self.entities.binary_search_by_key(&id, |e| e.id);
        let body = i.ok().and_then(|i| self.entities[i].body2.as_mut());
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
        let i = self.entities.binary_search_by_key(&id, |e| e.id);
        let body = i.ok().and_then(|i| self.entities[i].body2.as_mut());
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
            let Some(b) = e.body2.as_mut().filter(|b| b.on) else { continue };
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
    /// Läufer, die sich überdecken, weichen einander weich aus
    fn apart(&mut self, p: &Plane) {
        let of =
            |e: &Entity| Some(e.body2.as_ref().filter(|b| b.on && b.mover.is_some())?.desc.apart).filter(|a| *a > 0.0);
        let all: Vec<usize> = (0..self.entities.len()).filter(|i| of(&self.entities[*i]).is_some()).collect();
        for (n, i) in all.iter().enumerate() {
            for j in &all[n + 1..] {
                let (a, b) = (&self.entities[*i], &self.entities[*j]);
                let ((a0, a1), (b0, b1)) = (a.box2().unwrap(), b.box2().unwrap());
                let over = (a1.min(b1) - a0.max(b0)).max(Vec2::ZERO);
                if over.x <= 0.0 || over.y <= 0.0 {
                    continue;
                }
                let k = of(a).unwrap().min(of(b).unwrap()) * 0.5;
                let d = ((a0 + a1) - (b0 + b1)) * 0.5;
                let free = p.desc.canvas.gravity == 0.0;
                let dir = if free { d.normalize_or(Vec2::X) } else { Vec2::X * if d.x < 0.0 { -1.0 } else { 1.0 } };
                let push = dir * if free { over.min_element() } else { over.x } * k * 0.5;
                for (t, by) in [(*i, push), (*j, -push)] {
                    let e = &mut self.entities[t];
                    let (lo, hi) = e.box2().unwrap();
                    if p.stage.solids.hit(lo + by, hi + by, e.id).is_none() {
                        e.pos += by.extend(0.0);
                    }
                }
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
            let Ok(i) = all.binary_search_by_key(&id, |e| e.id) else { return };
            let e = &mut all[i];
            (e.pos, e.rot) = (at.extend(e.pos.z), Quat::from_rotation_z(a));
            if let Some(b) = &mut e.body2 {
                b.last = (at, angle(e.rot));
            }
        });
    }
    /// Wer steht jetzt in einem Auslöser? Beim Hineingehen `touch`, beim Hinausgehen `leave`
    fn triggers(&mut self) {
        let on = |e: &&Entity| e.body2.as_ref().is_some_and(|b| b.on);
        let mut news = vec![];
        for t in self.entities.iter().filter(on) {
            let b = t.body2.as_ref().unwrap();
            if b.desc.kind != BodyKind::Trigger {
                continue;
            }
            let fits = |e: &&Entity| {
                let mover = e.body2.as_ref().is_some_and(|b| b.mover.is_some());
                e.id != t.id && if b.desc.only.is_empty() { mover } else { e.tags.contains(&b.desc.only) }
            };
            let now: BTreeSet<u32> =
                self.entities.iter().filter(on).filter(fits).filter(|e| overlap(t, e)).map(|e| e.id).collect();
            if now != b.inside {
                news.push((t.id, now));
            }
        }
        for (id, now) in news {
            let Some(e) = self.get_mut(id) else { continue };
            let (pos, b) = (e.pos, e.body2.as_mut().unwrap());
            let old = std::mem::replace(&mut b.inside, now.clone());
            let mut tell =
                |kind, by| self.events.push(Event::Note { kind, who: id, by, pos, name: String::new(), value: 0.0 });
            now.difference(&old).for_each(|by| tell("touch", *by));
            old.difference(&now).for_each(|by| tell("leave", *by));
        }
    }
    /// Strahl durch Karten und Körper: Ort, Richtung der Fläche, Entfernung, Ding
    pub fn ray2(&self, from: Vec2, dir: Vec2, max: f32, but: u32) -> Option<(Vec2, Vec2, f32, u32)> {
        let p = self.flat.as_ref()?;
        let by = dir.normalize_or_zero() * max;
        let a = p.stage.solids.ray(from, by, true).filter(|h| h.2 == 0 || h.2 != but);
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
impl World {
    /// Berühren sich zwei Dinge? Nur mit eingeschalteten Körpern
    pub fn meet2(&self, a: u32, b: u32) -> bool {
        let on = |id| self.get(id).filter(|e| e.body2.as_ref().is_some_and(|b| b.on));
        on(a).zip(on(b)).is_some_and(|(a, b)| overlap(a, b))
    }
}
/// Überdecken sich zwei Körper? Kreise genau, alles andere als aufrechter Kasten
fn overlap(a: &Entity, b: &Entity) -> bool {
    let ((a0, a1), (b0, b1)) = (a.box2().unwrap(), b.box2().unwrap());
    if a0.x >= b1.x || a1.x <= b0.x || a0.y >= b1.y || a1.y <= b0.y {
        return false;
    }
    let circle = |e: &Entity| e.body2.as_ref().is_some_and(|b| b.desc.shape == BodyShape::Circle);
    let far = |lo: Vec2, hi: Vec2, lo2: Vec2, hi2: Vec2| {
        let (m, r) = ((lo + hi) * 0.5, (hi.x - lo.x) * 0.5);
        (m.clamp(lo2, hi2) - m).length() < r
    };
    match (circle(a), circle(b)) {
        (true, true) => ((a0 + a1) - (b0 + b1)).length() < (a1.x - a0.x) + (b1.x - b0.x),
        (true, false) => far(a0, a1, b0, b1),
        (false, true) => far(b0, b1, a0, a1),
        _ => true,
    }
}

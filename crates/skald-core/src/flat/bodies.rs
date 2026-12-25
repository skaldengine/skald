//! Körper in 2D: Läufer, Festes, Loses und Auslöser. Erst zieht um, was fest ist, dann gehen die Läufer, dann fällt
//! das Lose, zuletzt melden die Auslöser, wer hineinging. Wer sich überdeckt, findet `meet.rs`.
use super::{Plane, ahead::Ahead};
use crate::world::{Entity, Event, FLAT, World};
use anyhow::{Context, Result};
use glam::{Quat, Vec2};
use skald_scene::flat2d::{
    BodyDesc, BodyKind, JointDesc, Mover, Space,
    solid::{Solid, Solids},
};
use std::collections::BTreeSet;

#[derive(Clone)]
pub struct Body2 {
    pub desc: BodyDesc,
    /// Nur Läufer
    pub mover: Option<Mover>,
    pub on: bool,
    pub wish: bool,
    /// Über das Netz geführt: Hier steht er nur da, wo ihn der Server hat
    pub led: bool,
    /// Er geht je Eingabe seines Spielers statt je Bild
    pub(crate) ahead: Option<Ahead>,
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
        let (inside, last) = (BTreeSet::new(), (Vec2::MAX, 0.0));
        Self { desc: d.clone(), mover, on: true, wish: true, led: false, ahead: None, wet: 0.0, inside, last }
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
/// Kasten um einen gedrehten Körper
fn turned(e: &Entity, d: &BodyDesc) -> (Vec2, Vec2) {
    let (r, scale) = (Vec2::from_angle(angle(e.rot)), e.scale.truncate());
    let (at, h) = (e.pos.truncate() + r.rotate(d.mid(scale)), d.half(scale));
    let h = Vec2::new(r.x.abs() * h.x + r.y.abs() * h.y, r.y.abs() * h.x + r.x.abs() * h.y);
    (at - h, at + h)
}
/// Was von einem Schritt an der Reihe ist
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Part {
    All,
    /// Mit dem Boden mitfahren und sich schieben lassen
    Carry,
    /// Fallen und gehen
    Walk,
}
/// Ein Schritt eines Läufers. `g`: Schwere der Szene, 0 = von oben gesehen
pub(super) fn stride(e: &mut Entity, all: &Solids, g: f32, dt: f32, part: Part, events: &mut Vec<Event>) {
    let (id, scale) = (e.id, e.scale.truncate());
    let Some(b) = e.body2.as_mut().filter(|b| b.on && !b.led) else { return };
    let (mid, pull) = (b.desc.mid(scale), g * b.desc.gravity);
    let Some(m) = &mut b.mover else { return };
    (m.half, m.top_down) = (b.desc.half(scale), g == 0.0);
    let (was, fell) = (m.ground, m.vel.y);
    if part != Part::Carry && !m.top_down {
        m.vel.y -= pull * dt;
    }
    let at = e.pos.truncate() + mid;
    let at = match part {
        Part::All => m.step(all, at, id, dt),
        Part::Carry => m.carry(all, at, id),
        Part::Walk => m.walk(all, at, id, dt),
    };
    e.pos = (at - mid).extend(e.pos.z);
    let mut tell =
        |kind, value| events.push(Event::Note { kind, who: id, by: 0, pos: e.pos, name: String::new(), value });
    if m.ground && !was {
        tell("land", -fell);
    }
    if m.crushed && part != Part::Walk {
        tell("crushed", 0.0);
    }
}
/// Was ihn beim Gehen aufhielt und lose ist, schiebt er vor sich her, so gut er kann
pub(super) fn press(e: &Entity, space: &mut Space, dt: f32) {
    let Some(b) = e.body2.as_ref().filter(|b| b.on && !b.led && b.desc.push > 0.0) else { return };
    let Some(m) = &b.mover else { return };
    let [(beside, x), (above, y)] = m.against;
    if beside != 0 {
        space.press(beside, Vec2::X * x, b.desc.push * dt);
    }
    // Von der Seite gesehen hebt niemand etwas mit dem Kopf hoch
    if above != 0 && m.top_down {
        space.press(above, Vec2::Y * y, b.desc.push * dt);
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
        self.rest2(id);
        Ok(())
    }
    /// Körper an- und abschalten
    pub fn body_on(&mut self, id: u32, on: bool) {
        let Some(p) = &mut self.flat else { return };
        let Some(i) = self.entities.at(id) else { return };
        let e = &mut self.entities[i];
        let Some(b) = &mut e.body2 else { return };
        if b.wish != on {
            b.wish = on;
            let (at, a, scale) = (e.pos.truncate(), angle(e.rot), e.scale.truncate());
            let loose = b.desc.kind == BodyKind::Loose && !b.led;
            match on && b.desc.kind != BodyKind::Trigger {
                true => p.space.add(id, &b.desc, at, a, scale, loose),
                false => p.space.remove(id),
            }
            b.on = on;
            self.rest2(id);
        }
    }
    /// Bewegt ihn von jetzt an nur der Server, oder wieder er selbst?
    pub fn lead2(&mut self, id: u32, led: bool) {
        let Some(b) = self.get_mut(id).and_then(|e| e.body2.as_mut()) else { return };
        b.ahead = None;
        if b.led == led {
            return;
        }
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
        for e in self.entities.of(FLAT) {
            let Some(b) = e.body2.as_ref().filter(|b| b.on) else { continue };
            // Loses, das der Server führt, ist für den eigenen Läufer eine Wand wie jede andere
            let (a, c) = match b.desc.kind {
                BodyKind::Solid => e.box2().unwrap(),
                BodyKind::Loose if b.led => turned(e, &b.desc),
                _ => continue,
            };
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
        let mut k = 0;
        while let Some(i) = self.entities.next(k, FLAT) {
            k = i + 1;
            // Wer angefasst wird, gilt als bewegt: also nur, wer geht
            if self.entities[i].body2.as_ref().is_none_or(|b| b.mover.is_none() || b.led || !b.on) {
                continue;
            }
            let e = &mut self.entities[i];
            let Some(b) = e.body2.as_deref_mut() else { continue };
            let part = if b.steps_ahead(dt) { Part::Carry } else { Part::All };
            stride(e, &p.stage.solids, g, dt, part, &mut self.events);
            if part == Part::All {
                press(e, &mut p.space, dt);
            }
        }
    }
    /// Lose Körper fallen. Alles andere ist für sie eine Wand
    fn fall2(&mut self, p: &mut Plane, dt: f32) {
        p.space.set_gravity(p.desc.canvas.gravity);
        let loose = p.space.any_loose();
        let mut k = 0;
        while let Some(i) = self.entities.next(k, FLAT) {
            k = i + 1;
            let e = &self.entities[i];
            let Some(b) = e.body2.as_ref().filter(|b| b.on && b.desc.kind != BodyKind::Trigger) else { continue };
            let now = (e.pos.truncate(), angle(e.rot));
            if loose {
                p.space.refit(e.id, &b.desc, e.scale.truncate());
            }
            if b.last != now {
                p.space.place(e.id, now.0, now.1);
                self.entities[i].body2.iter_mut().for_each(|b| b.last = now);
            }
        }
        let all = &mut self.entities;
        p.space.step(dt, |id, at, a| {
            let Some(i) = all.at(id) else { return };
            let rot = Quat::from_rotation_z(a);
            let now = (at, angle(rot));
            // Was liegt und schläft, fasst niemand an
            if all[i].body2.as_ref().is_some_and(|b| b.last == now) {
                return;
            }
            let e = &mut all[i];
            (e.pos, e.rot) = (at.extend(e.pos.z), rot);
            if let Some(b) = &mut e.body2 {
                b.last = now;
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

//! Hören: Geräusche laufen durch Türen und Gänge, nicht durch Mauern. Die Richtung ist die der Öffnung, durch die sie
//! kommen, darum sucht eine Wache zuerst dort.
use super::{Heard, Noise, Senses, sight};
use crate::{
    ai::Nav,
    world::{Event, World},
};
use glam::Vec3;
use skald_nav::{Field, Filter};

/// So weit kann ein Ohr von dem Ort weg sein, an dem jemand steht
const ROOM: f32 = 12.0;
/// So viele Meter zusätzlich kostet eine Wand
const WALL: f32 = 9.0;

impl Senses {
    /// Schritte und Treffer machen von selbst Lärm
    pub(super) fn overhear(&mut self, w: &World) {
        for e in &w.events {
            let (who, at, radius, kind) = match e {
                Event::Step { entity, pos, .. } => {
                    let v = w.get(*entity).and_then(|e| e.char.as_ref()).map_or(0.0, |c| c.vel.length());
                    // Schleichen 2 m, Gehen 5 m, Rennen 15 m
                    let far = 1.0 + 1.9 * v + 0.16 * v * v;
                    (*entity, *pos, far * self.profile(*entity).noise, "step")
                }
                Event::Hit { entity, pos, .. } => (*entity, *pos, 20.0, "fight"),
                _ => continue,
            };
            if radius > 0.5 && !self.team(who).is_empty() {
                self.noises.push(Noise { at, radius, who, kind: kind.into() });
            }
        }
    }
    pub(super) fn listen(&mut self, mut nav: Option<&mut Nav>, w: &mut World) {
        if self.noises.is_empty() {
            return;
        }
        let ear = |(id, d): (&u32, &super::SenseDesc)| Some((*id, d.hear, w.get(*id)?.pos));
        let ears: Vec<(u32, f32, Vec3)> = self.list.iter().filter(|l| l.1.hear > 0.0).filter_map(ear).collect();
        for n in std::mem::take(&mut self.noises) {
            let mut way: Option<Option<Field>> = None;
            for (id, hear, stands) in &ears {
                let (id, far) = (*id, n.radius * hear);
                // Die meisten sind viel zu weit weg. Das zu wissen, kostet am wenigsten
                if id == n.who || stands.distance_squared(n.at) > (far + ROOM).powi(2) {
                    continue;
                }
                if n.who != 0 && !self.hostile(id, n.who) {
                    continue;
                }
                let Some(ear) = w.get(id).map(sight::head) else { continue };
                let straight = ear.distance(n.at);
                if straight >= far {
                    continue;
                }
                self.rays += 1;
                let (mut dist, mut from) = (straight, n.at);
                if !sight::clear(w, ear, n.at + Vec3::Y * 0.4) {
                    dist = straight + WALL;
                    let f = way.get_or_insert_with(|| nav.as_deref_mut().and_then(|v| spread(v, &n)));
                    let around = f.as_ref().zip(nav.as_deref()).and_then(|(f, v)| {
                        let s = v.spot(0, w.get(id)?.pos)?;
                        Some((f.distance(s)?, f.door(s, &v.nets[0].mesh)))
                    });
                    if let Some((d, door)) = around.filter(|a| a.0 < dist) {
                        // Hinter der Öffnung, ungefähr so weit weg, wie es klingt
                        let dir = (door - ear).with_y(0.0).normalize_or_zero();
                        (dist, from) = (d, door + dir * (d - door.distance(ear)).clamp(0.0, 4.0));
                    }
                }
                if dist < far {
                    self.notice(w, id, &n, from, 1.0 - dist / far);
                }
            }
        }
    }
    fn notice(&mut self, w: &mut World, id: u32, n: &Noise, from: Vec3, loud: f32) {
        let now = w.time;
        self.heard.push(Heard { who: id, at: n.at, from, loud, time: now });
        let (kind, name) = ("heard", n.kind.clone());
        w.events.push(Event::Note { kind, who: id, by: n.who, pos: from, name, value: loud });
        if n.who != 0 {
            // Hören allein macht nur misstrauisch, entdeckt wird mit den Augen
            let had = self.tracks.get(&(id, n.who)).map_or(0.0, |t| t.aware);
            self.learn(id, n.who, (had + 0.12 + loud * 0.45).min(0.85), from, "sound", now);
        }
    }
}
/// Wie weit das Geräusch auf dem Netz kommt
fn spread(nav: &mut Nav, n: &Noise) -> Option<Field> {
    let s = nav.spot(0, n.at)?;
    let mut f = Filter::default();
    f.cost = [1.0; skald_nav::DOOR as usize];
    let mut scratch = std::mem::take(&mut nav.scratch);
    let field = nav.nets[0].mesh.field(&mut scratch, s, &f, n.radius * 1.3);
    nav.scratch = scratch;
    Some(field)
}

//! `[sound] bodies = true`: Bewegliche Dinge klingen von selbst. Ein Ruck ist ein Aufprall, wer liegt und sich dreht,
//! rollt, wer liegt und sich nicht dreht, rutscht.
use super::{Audio, item::Owner};
use crate::world::{LOOSE, Ring, World};
use glam::{Quat, Vec3};
use skald_sound::synth;
use std::collections::BTreeMap;

/// Weiter weg achtet niemand darauf (m)
const NEAR: f32 = 45.0;
/// So viel Tempo muss auf einen Schlag weg sein (m/s)
const KNOCK: f32 = 0.7;

struct Moving {
    pos: Vec3,
    rot: Quat,
    speed: Vec3,
    /// So lange klingt kein neuer Aufprall
    rest: f32,
    rolls: bool,
    fresh: bool,
    /// Liegt seit so vielen Sekunden auf etwas
    lies: f32,
}
#[derive(Default)]
pub(super) struct Bodies(BTreeMap<u32, Moving>);
impl Bodies {
    pub fn clear(&mut self) {
        self.0.clear();
    }
}
impl Audio {
    pub(super) fn run_bodies(&mut self, w: &World, _: f32) {
        // Die Welt kann stehen oder in Zeitlupe laufen
        if !w.scene.sound.bodies || w.dt < 1e-5 {
            // Was rollte, steht jetzt, und mit ihm sein Geräusch
            for (id, m) in self.bodies.0.iter_mut().filter(|b| b.1.rolls) {
                m.rolls = false;
                let own = Owner::Body(*id);
                self.items.iter_mut().filter(|i| i.owner == own && !i.leaving).for_each(|i| i.leave(0.12));
            }
            return;
        }
        let mut all = std::mem::take(&mut self.bodies.0);
        let loose = |e: &&crate::world::Entity| e.body.as_ref().is_some_and(|b| b.mass > 0.0 && b.on);
        let near: Vec<_> =
            w.entities.of(LOOSE).filter(loose).filter(|e| e.pos.distance(self.ear_by(e.pos, w)) < NEAR).collect();
        all.retain(|id, m| {
            let here = near.binary_search_by_key(id, |e| e.id).is_ok();
            if !here && m.rolls {
                self.stop(&Owner::Body(*id), 0.2);
            }
            here
        });
        for e in near {
            let m = all.entry(e.id).or_insert(Moving {
                pos: e.pos,
                rot: e.rot,
                speed: Vec3::ZERO,
                rest: 0.0,
                rolls: false,
                fresh: true,
                lies: 0.0,
            });
            let v = (e.pos - m.pos) / w.dt;
            let turn = m.rot.angle_between(e.rot) / w.dt;
            let knock = (v - m.speed - Vec3::NEG_Y * 9.81 * w.dt).length();
            (m.pos, m.rot, m.rest) = (e.pos, e.rot, m.rest - w.dt);
            // Hingestellt oder versetzt ist kein Stoß
            let odd = std::mem::take(&mut m.fresh) || v.length() > 80.0;
            m.speed = if odd { Vec3::ZERO } else { v };
            if odd {
                continue;
            }
            let mass = e.body.as_ref().map_or(1.0, |b| b.mass);
            // Woraus es ist, fragt nur, wer klingt: Der Name kostet, und die meisten Dinge liegen still
            let own = || w.matter(e.id, e.pos);
            if knock > KNOCK && m.rest <= 0.0 {
                m.rest = 0.07;
                let under = w.phys.ray(e.pos, Vec3::NEG_Y, 3.0, w.height.as_deref()).map_or(0, |h| h.entity);
                let floor = if under == e.id { "stone".into() } else { w.matter(under, e.pos) };
                let force = (knock / 7.0).min(1.0).sqrt() * (mass / 40.0).powf(0.2).min(1.3);
                let deep = (mass / 12.0).powf(-0.18).clamp(0.45, 1.8);
                let how = Ring { pos: Some(e.pos), pitch: Some(deep), size: Some(1.0), ..Default::default() };
                self.hit(&own(), &floor, force, &how, w);
            }
            m.lies = if knock < 0.35 && v.y.abs() < v.length() * 0.8 { m.lies + w.dt } else { 0.0 };
            let along = v.length();
            let go = m.lies > 0.08 && along > 0.25;
            if go {
                let kind = if turn > along * 0.7 { "roll" } else { "slide" };
                let tone = (mass / 15.0).powf(-0.2).clamp(0.4, 1.8);
                let hard = if own() == "wood" { 0.35 } else { 0.7 };
                let how = Ring {
                    on: Some(e.id),
                    size: Some(1.0),
                    values: Some([(along / 6.0).min(1.0), tone, 0.5, hard]),
                    ..Default::default()
                };
                let loud = (along / 4.0).min(1.0) * (mass / 60.0).powf(0.25).min(1.5);
                self.keep(Owner::Body(e.id), &format!("{}{kind}", synth::PREFIX), loud, 0.08, &how, w);
            } else if m.rolls {
                self.stop(&Owner::Body(e.id), 0.12);
            }
            m.rolls = go;
        }
        self.bodies.0 = all;
    }
}
